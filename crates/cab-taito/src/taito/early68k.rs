//! Early Taito 68000 arcade board drivers (10 MAME board families, 67 ROM sets):
//!
//! - `taito_rastan`: *Rastan* (`PC080SN` + `PC090OJ` + `YM2151` + `MSM5205`)
//! - `taito_x`: *Superman*, *Twin Hawk*, *Gigandes*, *Kyukyoku no Striker*, *Ball Brothers*
//!   (SETA `X1-001` + `YM2610`/`YM2151` + `CChipHle` for *Superman*)
//! - `taito_h`: *Syvalion*, *Recordbreaker*, *Dynamite League*, *Tetris (Taito H)*
//!   (`TC0080VCO` + `YM2610`)
//! - `taito_rbisland`: *Rainbow Islands*, *Rainbow Islands Extra*, *Jumping*
//!   (`PC080SN` + `PC090OJ` + `CChipHle` + `YM2151` / dual `YM2203`)
//! - `taito_opwolf`: *Operation Wolf*, *Operation Bear*
//!   (`PC080SN` + `PC090OJ` + `CChipHle` + light-gun + `YM2151` + dual `MSM5205`)
//! - `taito_othunder`: *Operation Thunderbolt*
//!   (`TC0100SCN` + zooming spritemap sprites + `TC0110PCR` + ADC0808 + 93C46 EEPROM + `YM2610`)
//! - `taito_volfied`: *Volfied*
//!   (512x256 bitmap VRAM + `PC090OJ` + `CChipHle` + 8192-color palette + `YM2203`)
//! - `taito_darius`: *Darius*
//!   (Dual 68000 + triple-screen `864x224` double-width `PC080SN` + sprites + 2bpp FG + dual `YM2203`)
//! - `taito_ninjaw`: *The Ninja Warriors*, *Darius II*
//!   (Dual 68000 + triple-screen `864x224` triple `TC0100SCN` + triple `TC0110PCR` + `YM2610`)
//! - `taito_warriorb`: *Warrior Blade*, *Sagaia*, *Darius II (dual screen)*
//!   (Single 16 MHz 68000 + dual-screen `640x232`/`640x240` dual `TC0100SCN` + `TC0110PCR` + `YM2610`)
//!
//! Hardware architecture derived from audited MAME `mame0289`
//! (`src/mame/taito/rastan.cpp`, `opwolf.cpp`, `darius.cpp` [GPL-2.0+];
//! `taito_x.cpp`, `taito_h.cpp`, `taito_h.h`, `taito_h_v.cpp`, `rbisland.cpp`,
//! `othunder.cpp`, `othunder.h`, `othunder_v.cpp`, `volfied.cpp`, `ninjaw.cpp`,
//! `warriorb.cpp`, and `src/devices/video/x1_001.cpp` [BSD-3-Clause]).

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::levels::{DOUBLE, MSM5205, YM2151, YM2203_FM, YM2203_SSG, YM2610_SSG, half, route};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_m68000::{Bus as M68kBus, Cpu as M68kCpu};
use forge_msm5205::Msm5205;
use forge_state::{StateIo, Stateful};
use forge_ym2151::Ym2151;
use forge_ym2203::Ym2203;
use forge_ym2610::Ym2610;
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use super::cchip_prog;
use super::taito_z::{assemble_64bit_words_region, decode_taito_z_sprites};
use crate::cps1::eeprom::Eeprom93c46;
use crate::taito::chips::{
    CChipGame, CChipHle, OpnbGains, PaletteFormat, Pc080Sn, Pc090Oj, Tc0080SpritePriority,
    Tc0080Vco, Tc0100Scn, Tc0110Pcr, Tc0140Syt, Tc0220Ioc, blit_indexed_to_fb, combine_64bit_bytes,
    decode_8x8_4bpp_packed_msb, decode_16x16_4bpp_packed_lsb, decode_16x16_4bpp_packed_msb,
    decode_16x16_4bpp_tc0080vco, decode_taito_color, pal5bit, state_u16_slice,
};
use crate::taito::ports::Ports;
use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput, VideoFrame};

/// Board driver identifier for *Rastan* hardware.
pub const RASTAN_DRIVER_ID: &str = "taito_rastan";
/// Board driver identifier for Taito X-System hardware.
pub const TAITO_X_DRIVER_ID: &str = "taito_x";

/// The input ports `early68k_input_ports.tsv` lists, in its column order.
const E68K_PORT_TAGS: [&str; 5] = ["DSWA", "DSWB", "IN0", "IN1", "IN2"];
const E68K_PORTS: &str = include_str!("early68k_input_ports.tsv");
/// Board driver identifier for Taito H-System hardware.
pub const TAITO_H_DRIVER_ID: &str = "taito_h";
/// Board driver identifier for *Rainbow Islands* hardware.
pub const RBISLAND_DRIVER_ID: &str = "taito_rbisland";
/// Board driver identifier for *Operation Wolf* hardware.
pub const OPWOLF_DRIVER_ID: &str = "taito_opwolf";
/// Board driver identifier for *Operation Thunderbolt* hardware.
pub const OTHUNDER_DRIVER_ID: &str = "taito_othunder";
/// Board driver identifier for *Volfied* hardware.
pub const VOLFIED_DRIVER_ID: &str = "taito_volfied";
/// Board driver identifier for *Darius* hardware.
pub const DARIUS_DRIVER_ID: &str = "taito_darius";
/// Board driver identifier for *The Ninja Warriors* / *Darius II* hardware.
pub const NINJAW_DRIVER_ID: &str = "taito_ninjaw";
/// Board driver identifier for *Warrior Blade* / *Sagaia* hardware.
pub const WARRIORB_DRIVER_ID: &str = "taito_warriorb";

const SCANLINES_PER_FRAME: u32 = 262;

/// Operation Wolf's C-Chip writes four play parameters for the difficulty switch (`0x15` bits
/// 0-1) to `0x2C`, `0x77`, `0x25` and `0x26`; without them no enemy appears. The values are those
/// `opwolfb`'s sub CPU writes there.
const OPWOLF_DIFFICULTY: [[u8; 4]; 4] =
    [[0x20, 6, 0x07, 0x03], [0x25, 6, 0x0E, 0x06], [0x3C, 4, 0x13, 0x0F], [0x31, 5, 0x0F, 0x0B]];
const VBLANK_LINE: u32 = 240;

/// One of Operation Wolf's two MSM5205 voices at 8 kHz (384 kHz / 48), playing 4-bit ADPCM
/// from the `adpcm` region, high nibble first (MAME `opwolf.cpp` `adpcm_w`, `msm5205_vck_w`).
#[derive(Clone, Default)]
struct OpwolfAdpcm {
    /// Registers 0-7: start (0-1) and end (2-3) in 16-byte units, 4 starts it, 5 the volume.
    regs: [u8; 8],
    pos: u32,
    end: u32,
    /// The byte whose low nibble goes out at the next clock.
    low: Option<u8>,
    msm: Msm5205,
}

impl OpwolfAdpcm {
    fn write(&mut self, offset: usize, data: u8) {
        self.regs[offset & 7] = data;
        if offset == 4 {
            self.pos = u32::from(u16::from_le_bytes([self.regs[0], self.regs[1]])) << 4;
            self.end = u32::from(u16::from_le_bytes([self.regs[2], self.regs[3]])) << 4;
            self.msm.set_reset(false);
        }
    }

    /// One clock of the voice: the next nibble to the chip, then the chip's step.
    fn clock(&mut self, rom: &[u8]) {
        if let Some(byte) = self.low.take() {
            self.msm.write_data(byte & 0x0F);
            if self.pos == self.end {
                self.msm.set_reset(true);
            }
        } else {
            let byte = rom.get(self.pos as usize).copied().unwrap_or(0);
            self.pos = (self.pos + 1) & 0x7_FFFF;
            self.msm.write_data(byte >> 4);
            self.low = Some(byte);
        }
        self.msm.step_vck();
    }

    fn state(&mut self, io: &mut StateIo) {
        io.bytes(&mut self.regs);
        self.pos.state(io);
        self.end.state(io);
        let mut low = self.low.map_or(-1i16, i16::from);
        low.state(io);
        self.low = u8::try_from(low).ok();
        self.msm.state(io);
    }
}

/// The MSM5205 voice of *Rastan* and *Darius* at 8 kHz (384 kHz / 48).
#[derive(Clone, Default)]
struct Voice {
    msm: Msm5205,
    rom: Vec<u8>,
    pos: u16,
    /// The next nibble is the low one.
    low: bool,
    /// Z80 cycles since the last clock of the voice.
    acc: u64,
    buf: Vec<i16>,
}

/// Z80 cycles (4 MHz) of one MSM5205 clock.
const VOICE_CYCLES: u64 = 500;

impl Voice {
    fn reset(&mut self) {
        self.msm.reset();
        self.msm.set_reset(true);
        (self.pos, self.low, self.acc) = (0, false, 0);
        self.buf.clear();
    }

    /// *Rastan*'s voice (MAME `rastan.cpp`): a counter over its ROM that runs on while the chip is
    /// held in reset.
    fn run_counter(&mut self, cycles: u64, render_audio: bool) {
        self.acc += cycles;
        while self.acc >= VOICE_CYCLES {
            self.acc -= VOICE_CYCLES;
            self.low = !self.low;
            let byte = self.rom.get(usize::from(self.pos)).copied().unwrap_or(0);
            if self.low {
                self.pos = self.pos.wrapping_add(1);
                self.msm.write_data(byte >> 4);
            } else {
                let last = self.rom.get(usize::from(self.pos.wrapping_sub(1))).copied();
                self.msm.write_data(last.unwrap_or(0) & 0x0F);
            }
            let s = self.msm.step_vck();
            if render_audio {
                self.buf.extend([s, s]);
            }
        }
    }

    fn state(&mut self, io: &mut StateIo) {
        self.msm.state(io);
        self.pos.state(io);
        self.low.state(io);
        self.acc.state(io);
    }
}

/// *Darius*'s mixer and the latch to the Z80 that plays its samples (MAME `darius.cpp`).
#[derive(Clone, Copy, Default)]
struct DariusSound {
    /// `0xC000` to `0xD000`: FM of each chip, SSG of each chip, samples.
    pan: [u8; 5],
    /// The two YM2203s' ports A and B.
    vol: [u8; 4],
    command: u8,
    nmi_on: bool,
    /// The sample CPU's cycle of the next MSM5205 clock.
    next_vck: u64,
}

/// A volume nibble of *Darius* in 1/100: 32 dB in 15 steps.
const DARIUS_VOLUME: [i32; 16] = [2, 3, 4, 5, 6, 8, 10, 14, 17, 22, 29, 37, 47, 61, 78, 100];

impl DariusSound {
    /// The gains to the left and the right, in 1/256, of a pan byte and a volume.
    fn gains(pan: u8, vol: i32) -> [i32; 2] {
        [i32::from(pan), 0xFF - i32::from(pan)].map(|p| ((p * vol) >> 8) * 256 / 100)
    }

    /// Of YM2203 `n`: its FM and its SSG, whose three channels have a volume each.
    fn opn(&self, n: usize) -> [[i32; 2]; 2] {
        let [a, b] = [self.vol[2 * n], self.vol[2 * n + 1]];
        let v = |x: u8| DARIUS_VOLUME[usize::from(x & 0x0F)];
        let ssg = (v(a >> 4) + v(b >> 4) + v(b)) / 3;
        [Self::gains(self.pan[n], v(a)), Self::gains(self.pan[2 + n], ssg)]
    }

    fn voice(&self) -> [i32; 2] {
        [self.pan[4], self.pan[4] >> 4].map(|p| DARIUS_VOLUME[usize::from(p & 0x0F)] * 256 / 100)
    }

    fn state(&mut self, io: &mut StateIo) {
        io.bytes(&mut self.pan);
        io.bytes(&mut self.vol);
        self.command.state(io);
        self.nmi_on.state(io);
        self.next_vck.state(io);
    }
}

/// The pan bytes that let everything through, as before the first write.
const fn opnb_pan_at_rest(kind: BoardKind) -> [u8; 4] {
    match kind {
        BoardKind::Othunder => [0x1F; 4],
        BoardKind::Warriorb => [33; 4],
        _ => [0xFF; 4],
    }
}

/// TC0060DCA gain of a volume byte in 1/4096 (`1 / (1 + e^(-10 (v / 256 - 0.6)))`, the curve MAME
/// `tc0060dca.cpp` gives as measured).
fn tc0060dca_gain(v: u8) -> i32 {
    let x = f64::from(v) / 256.0 - 0.6;
    (4096.0 / (1.0 + (-10.0 * x).exp())).round() as i32
}
/// 68000 cycles (12 MHz) from an ADC0808 start to its end of conversion: about 72 clocks at
/// 500 kHz (16 MHz / 32 on the Operation Thunderbolt board; 64 clocks a conversion, data sheet).
const ADC0808_CONVERSION_CYCLES: u64 = 72 * 24;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum BoardKind {
    Rastan,
    TaitoX,
    TaitoH,
    Rbisland,
    Opwolf,
    Othunder,
    Volfied,
    Darius,
    Ninjaw,
    Warriorb,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SoundKind {
    /// `0xE000` YM2610, `0xE200` SYT, `0xF200` bank, `0xC000..0xDFFF` RAM.
    Ym2610F2,
    /// `0xE000` YM2151, `0xE200` SYT, `0xF200` bank, `0xC000..0xDFFF` RAM (`daisenpu`/`twinhawk`).
    Ym2151F2,
    /// `0x9000` YM2151, `0xA000` SYT, `0x8000..0x8FFF` RAM (`rastan`, `rbisland`, `opwolf`).
    Ym2151Early,
    /// `0x8800` SYT, `0x9000` YM2203, `0x8000..0x87FF` RAM (`volfied`).
    Ym2203Volfied,
    /// `0x9000`/`0xA000` dual YM2203, `0xB000` SYT, `0xDC00` bank, `0x8000..0x8FFF` RAM (`darius`).
    DualYm2203Darius,
    /// `0xB000`/`0xB400` dual YM2203, `0xB800` soundlatch, `0x8000..0x8FFF` RAM (`jumping`).
    DualYm2203Jumping,
}

/// Decodes 16x16 4-quadrant 4-plane planar tiles (`taito_x`, `darius`).
fn decode_16x16_4quad_4plane(rom: &[u8]) -> Vec<u8> {
    let tiles = rom.len() / 128;
    if tiles == 0 {
        return vec![0; 256];
    }
    let mut out = vec![0u8; tiles * 256];
    for t in 0..tiles {
        for qy in 0..2 {
            for qx in 0..2 {
                let q_off = t * 128 + (qy * 2 + qx) * 32;
                for y in 0..8 {
                    let src = q_off + y * 4;
                    let p0 = rom[src];
                    let p1 = rom[src + 1];
                    let p2 = rom[src + 2];
                    let p3 = rom[src + 3];
                    let dst = t * 256 + (qy * 8 + y) * 16 + qx * 8;
                    for x in 0..8 {
                        let s = 7 - x;
                        out[dst + x] = (((p0 >> s) & 1) << 3)
                            | (((p1 >> s) & 1) << 2)
                            | (((p2 >> s) & 1) << 1)
                            | ((p3 >> s) & 1);
                    }
                }
            }
        }
    }
    out
}

/// Decodes Darius 8x8 2bpp text tiles (`STEP2(0,8)`, 16 bytes/tile).
fn decode_darius_text_8x8(rom: &[u8]) -> Vec<u8> {
    let tiles = rom.len() / 16;
    if tiles == 0 {
        return vec![0; 64];
    }
    let mut out = vec![0u8; tiles * 64];
    for t in 0..tiles {
        for y in 0..8 {
            let p0 = rom[t * 16 + y * 2];
            let p1 = rom[t * 16 + y * 2 + 1];
            let dst = t * 64 + y * 8;
            for x in 0..8 {
                let s = 7 - x;
                out[dst + x] = (((p0 >> s) & 1) << 1) | ((p1 >> s) & 1);
            }
        }
    }
    out
}

/// Decodes Ninja Warriors / Darius II 16x16 4-plane nibble-interleaved sprites (`STEP4(0,4)`).
fn decode_ninjaw_16x16(rom: &[u8]) -> Vec<u8> {
    let tiles = rom.len() / 128;
    if tiles == 0 {
        return vec![0; 256];
    }
    let mut out = vec![0u8; tiles * 256];
    for t in 0..tiles {
        for qy in 0..2 {
            for qx in 0..2 {
                let q_off = t * 128 + (qy * 2 + qx) * 32;
                for y in 0..8 {
                    let dst = t * 256 + (qy * 8 + y) * 16 + qx * 8;
                    for half in 0..2 {
                        let src = q_off + y * 4 + half * 2;
                        let b0 = rom[src];
                        let b1 = rom[src + 1];
                        let p0 = (b0 >> 4) & 0x0F;
                        let p1 = b0 & 0x0F;
                        let p2 = (b1 >> 4) & 0x0F;
                        let p3 = b1 & 0x0F;
                        for px in 0..4 {
                            // STEP4(3, -1) => bit 0 is leftmost pixel px=0? Wait: MAME bit 3..0
                            // where bit 0 is MSB of nibble, so bit (3 - px) is LSB->MSB!
                            let s = px;
                            out[dst + half * 4 + px] = (((p0 >> s) & 1) << 3)
                                | (((p1 >> s) & 1) << 2)
                                | (((p2 >> s) & 1) << 1)
                                | ((p3 >> s) & 1);
                        }
                    }
                }
            }
        }
    }
    out
}

fn assemble_64bit_bytes_region(rom_set: &LoadedRomSet, prefix: &str) -> Vec<u8> {
    let b0 = rom_set.region(&format!("{prefix}_b0")).unwrap_or(&[]);
    let b1 = rom_set.region(&format!("{prefix}_b1")).unwrap_or(&[]);
    let b2 = rom_set.region(&format!("{prefix}_b2")).unwrap_or(&[]);
    let b3 = rom_set.region(&format!("{prefix}_b3")).unwrap_or(&[]);
    let b4 = rom_set.region(&format!("{prefix}_b4")).unwrap_or(&[]);
    let b5 = rom_set.region(&format!("{prefix}_b5")).unwrap_or(&[]);
    let b6 = rom_set.region(&format!("{prefix}_b6")).unwrap_or(&[]);
    let b7 = rom_set.region(&format!("{prefix}_b7")).unwrap_or(&[]);
    let has_bytes = !b0.is_empty() || !b1.is_empty() || !b2.is_empty() || !b3.is_empty();
    let has_words = rom_set.region(&format!("{prefix}_w0")).is_some_and(|r| !r.is_empty());
    if has_words && has_bytes {
        // Hybrid TC0080VCO layout (e.g. dleague): lower bank is 4x16-bit word lanes,
        // upper bank is 8x8-bit byte lanes.
        let mut out = assemble_64bit_words_region(rom_set, prefix);
        out.extend_from_slice(&combine_64bit_bytes([b0, b1, b2, b3, b4, b5, b6, b7]));
        return out;
    }
    if !has_bytes {
        return assemble_64bit_words_region(rom_set, prefix);
    }
    combine_64bit_bytes([b0, b1, b2, b3, b4, b5, b6, b7])
}

#[inline]
fn decode_opwolf_color(w: u16) -> [u8; 4] {
    // xRGBRRRRGGGGBBBB_bit0
    let r = ((w >> 7) & 0x1E) | ((w >> 14) & 1);
    let g = ((w >> 3) & 0x1E) | ((w >> 13) & 1);
    let b = ((w << 1) & 0x1E) | ((w >> 12) & 1);
    [pal5bit(r), pal5bit(g), pal5bit(b), 0xFF]
}

struct Early68kState {
    kind: BoardKind,
    shortname: &'static str,
    sound_kind: SoundKind,
    m68k_clock_hz: u64,
    z80_clock_hz: u64,
    has_sub_68k: bool,
    has_sub_z80: bool,
    has_cchip: bool,
    has_eeprom: bool,
    is_jumping: bool,
    is_opwolfb: bool,
    /// Operation Wolf's gun offsets `(x, y)` added to the beam position, from the bytes the
    /// program keeps at `0x3FFB1` and `0x3FFAF` (`init_opwolf` in MAME `opwolf.cpp`).
    gun_offs: (i32, i32),
    is_syvalion: bool,
    is_tetristh: bool,
    is_dleague: bool,
    is_warriorb_map: bool,
    screen_w: usize,
    screen_h: usize,
    vis_x: i32,
    vis_y: i32,
    vblank_irq: u8,

    // ROMs & RAMs.
    main_rom: Vec<u8>,
    sub_rom: Vec<u8>,
    /// The program of *Darius*'s sample CPU.
    adpcm_prog: Vec<u8>,
    main_ram: Vec<u8>,
    sub_ram: Vec<u8>,
    shared_ram: Vec<u8>,
    extra_ram: Vec<u8>,
    spriteram: Vec<u16>,
    fg_ram: Vec<u16>,
    spritemap: Vec<u16>,
    gfx_sprites: Vec<u8>,
    sprite_count: usize,
    gfx_text: Vec<u8>,
    text_count: usize,

    // SETA X1-001 (taito_x).
    x1_ylow: Vec<u8>,
    x1_ctrl: [u8; 8],
    x1_code: Vec<u16>,

    // Volfied bitmap VRAM & 8192-entry palette.
    volfied_vram: Vec<u16>,
    volfied_ctrl: u16,
    volfied_mask: u16,
    volfied_pal: Vec<u16>,

    // Custom chips (optional depending on board).
    pc080: Option<Pc080Sn>,
    pc090: Option<Pc090Oj>,
    vco: Option<Tc0080Vco>,
    scn: Vec<Tc0100Scn>,
    pal: Vec<Tc0110Pcr>,
    syt: Tc0140Syt,
    ioc: Tc0220Ioc,
    cchip: CChipHle,
    cchip_eprom: Vec<u8>,
    eeprom: Eeprom93c46,

    // Misc latches.
    cpua_ctrl: u8,
    sub_in_reset: bool,
    coin_word: u16,
    sprite_ctrl: u16,
    sound_latch: u8,
    adc_latch: u8,
    adc_irq: bool,
    /// CPU A cycle at which the ADC0808's conversion ends and raises IRQ 6 (`u64::MAX`: none).
    adc_due: u64,
    /// CPU A's cycle at the access being made (not saved: set before each write).
    cpua_now: u64,
    /// The `opwolfb` sub Z80's interrupt, raised at vertical blank and held until taken
    /// (`irq0_line_hold` on the screen's VBLANK in MAME `opwolf.cpp`).
    sub_z80_int: bool,
    irq_vbl_a: bool,
    irq_vbl_b: bool,
    z80_reset_requested: bool,
    syt_prev_nmi: bool,
    opwolf_coin_prev: u8,
    /// Operation Wolf's ADPCM voices, their ROM and the two TC0060DCA volume pairs: the
    /// voices' (`adpcm_w` register 5) and the master left and right (`0xD000`, `0xE000`).
    opwolf_adpcm: [OpwolfAdpcm; 2],
    opwolf_adpcm_rom: Vec<u8>,
    opwolf_vol: [u8; 4],
    opwolf_gain: [i32; 4],
    opwolf_adpcm_acc: u32,
    /// The MSM5205 of *Rastan* and *Darius*.
    voice: Voice,
    /// *Darius*'s pan and volume controls and its ADPCM CPU's command.
    darius: DariusSound,
    /// The YM2610's pan bytes (`0xE400`).
    opnb_pan: [u8; 4],
    track_x: u8,
    track_y: u8,

    // Audio Z80 & synths.
    z80_rom: Vec<u8>,
    z80_ram: Vec<u8>,
    z80_bank: u8,
    ym2610: Ym2610,
    ym2151: Ym2151,
    ym2203_a: Ym2203,
    ym2203_b: Ym2203,
    adpcm_a: Vec<u8>,
    adpcm_b: Vec<u8>,
    synth_cycle_rem: u64,
    last_z80_cycle: u64,
    render_audio: bool,
    stereo_buf: Vec<i16>,

    // Live inputs.
    input: FrameInput,
    /// The game's input ports as MAME defines them (`early68k_input_ports.tsv`), when listed.
    ports: Option<Ports>,
    dsw_a: u8,
    dsw_b: u8,
}

impl Early68kState {
    fn new(kind: BoardKind, rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let sn = rom_set.desc.shortname;
        let main_rom = rom_set.require_region("maincpu")?.to_vec();
        let z80_rom = rom_set.region("audiocpu").unwrap_or(&[]).to_vec();
        let adpcm_a = rom_set.region("ymsnd:adpcma").unwrap_or(&[]).to_vec();
        let adpcm_b = rom_set.region("ymsnd:adpcmb").unwrap_or(&[]).to_vec();

        let is_jumping = kind == BoardKind::Rbisland && sn.starts_with("jumping");
        let is_opwolfb = kind == BoardKind::Opwolf && sn == "opwolfb";
        let rom_byte = |a: usize| i32::from(main_rom.get(a).copied().unwrap_or(0));
        let gun_offs = match kind {
            BoardKind::Opwolf if is_opwolfb => (-2, 17),
            BoardKind::Opwolf => (0xEC - rom_byte(0x3_FFB1), 0x1C - rom_byte(0x3_FFAF)),
            _ => (0, 0),
        };
        let is_syvalion = kind == BoardKind::TaitoH && sn.starts_with("syvalion");
        let is_tetristh = kind == BoardKind::TaitoH && sn == "tetristh";
        let is_dleague = kind == BoardKind::TaitoH && sn.starts_with("dleague");
        let is_warriorb_map = kind == BoardKind::Warriorb && sn == "warriorb";
        let is_superman = kind == BoardKind::TaitoX && sn.starts_with("superman");
        let is_twinhawk =
            kind == BoardKind::TaitoX && (sn.starts_with("twinhawk") || sn.starts_with("daisenpu"));

        let sound_kind = match kind {
            BoardKind::Rastan | BoardKind::Opwolf => SoundKind::Ym2151Early,
            BoardKind::Rbisland => {
                if is_jumping {
                    SoundKind::DualYm2203Jumping
                } else {
                    SoundKind::Ym2151Early
                }
            }
            BoardKind::TaitoX => {
                if is_twinhawk {
                    SoundKind::Ym2151F2
                } else {
                    SoundKind::Ym2610F2
                }
            }
            BoardKind::TaitoH | BoardKind::Othunder | BoardKind::Ninjaw | BoardKind::Warriorb => {
                SoundKind::Ym2610F2
            }
            BoardKind::Volfied => SoundKind::Ym2203Volfied,
            BoardKind::Darius => SoundKind::DualYm2203Darius,
        };

        let m68k_clock_hz = match kind {
            BoardKind::TaitoH | BoardKind::Othunder => 12_000_000,
            BoardKind::Warriorb => 16_000_000,
            BoardKind::Rbisland if is_jumping => 9_216_000,
            _ => 8_000_000,
        };
        let z80_clock_hz = if is_jumping { 6_000_000 } else { 4_000_000 };
        let has_sub_68k = matches!(kind, BoardKind::Darius | BoardKind::Ninjaw);
        let has_sub_z80 = is_opwolfb;
        let has_cchip =
            matches!(kind, BoardKind::Rbisland | BoardKind::Opwolf | BoardKind::Volfied)
                && !is_jumping
                && !is_opwolfb
                || is_superman;
        let has_eeprom = kind == BoardKind::Othunder;

        let cchip_game = match kind {
            BoardKind::TaitoX => CChipGame::Superman,
            BoardKind::Rbisland => CChipGame::Rbisland,
            BoardKind::Opwolf => CChipGame::Opwolf,
            BoardKind::Volfied => CChipGame::Volfied,
            _ => CChipGame::Generic,
        };

        let cchip_eprom = rom_set.region("cchip:cchip_eprom").unwrap_or(&[]).to_vec();
        let sub_rom = if kind == BoardKind::Darius {
            rom_set.region("cpub").unwrap_or(&[]).to_vec()
        } else {
            rom_set.region("sub").unwrap_or(&[]).to_vec()
        };

        let screen_w = rom_set.desc.screen.width as usize;
        let screen_h = rom_set.desc.screen.height as usize;
        let (vis_x, vis_y) = match kind {
            BoardKind::Rastan | BoardKind::Opwolf | BoardKind::Volfied | BoardKind::Darius => {
                (0, 8)
            }
            BoardKind::TaitoX => (0, if is_twinhawk { 16 } else { 8 }),
            BoardKind::TaitoH => {
                if is_syvalion {
                    (0, 48)
                } else {
                    (16, 32)
                }
            }
            BoardKind::Rbisland | BoardKind::Othunder => (0, 16),
            BoardKind::Ninjaw => (0, 24),
            BoardKind::Warriorb => (0, if is_warriorb_map { 24 } else { 16 }),
        };

        let vblank_irq = match kind {
            BoardKind::Rastan | BoardKind::Opwolf | BoardKind::Othunder => 5,
            BoardKind::TaitoX => {
                if is_superman {
                    6
                } else {
                    2
                }
            }
            BoardKind::TaitoH => {
                if is_dleague {
                    1
                } else {
                    2
                }
            }
            _ => 4,
        };

        let pc080 = match kind {
            BoardKind::Rastan | BoardKind::Rbisland | BoardKind::Opwolf => {
                let raw = rom_set.region("pc080sn").unwrap_or(&[]);
                Some(Pc080Sn::new(decode_8x8_4bpp_packed_msb(raw), false))
            }
            BoardKind::Darius => {
                let raw = rom_set.region("pc080sn").unwrap_or(&[]);
                let mut s = Pc080Sn::new(decode_8x8_4bpp_packed_msb(raw), true);
                s.x_offset = -16;
                s.y_offset = 8;
                Some(s)
            }
            _ => None,
        };

        let pc090 = match kind {
            BoardKind::Rastan | BoardKind::Opwolf | BoardKind::Volfied => {
                let raw = rom_set.region("pc090oj").unwrap_or(&[]);
                Some(Pc090Oj::new(decode_16x16_4bpp_packed_msb(raw), true))
            }
            BoardKind::Rbisland if !is_jumping => {
                let raw = rom_set.region("pc090oj").unwrap_or(&[]);
                Some(Pc090Oj::new(decode_16x16_4bpp_packed_msb(raw), true))
            }
            _ => None,
        };

        let vco = if kind == BoardKind::TaitoH {
            let raw = assemble_64bit_bytes_region(rom_set, "tc0080vco");
            let mut v = Tc0080Vco::new(decode_16x16_4bpp_tc0080vco(&raw), is_syvalion);
            v.bg_xoffs = 1;
            v.bg_yoffs = 1;
            Some(v)
        } else {
            None
        };

        let scn = match kind {
            BoardKind::Othunder => {
                let raw = rom_set.region("tc0100scn").unwrap_or(&[]);
                let mut s = Tc0100Scn::new(decode_8x8_4bpp_packed_msb(raw));
                s.x_offset = 4;
                vec![s]
            }
            BoardKind::Ninjaw => {
                let raw1 = rom_set.region("tc0100scn_1").unwrap_or(&[]);
                let raw2 = rom_set.region("tc0100scn_2").unwrap_or(raw1);
                let raw3 = rom_set.region("tc0100scn_3").unwrap_or(raw1);
                let g1 = decode_8x8_4bpp_packed_msb(raw1);
                let g2 = if raw2.as_ptr() == raw1.as_ptr() {
                    g1.clone()
                } else {
                    decode_8x8_4bpp_packed_msb(raw2)
                };
                let g3 = if raw3.as_ptr() == raw1.as_ptr() {
                    g1.clone()
                } else {
                    decode_8x8_4bpp_packed_msb(raw3)
                };
                let mut v = vec![Tc0100Scn::new(g1), Tc0100Scn::new(g2), Tc0100Scn::new(g3)];
                for s in &mut v {
                    s.x_offset = 22;
                }
                v
            }
            BoardKind::Warriorb => {
                let raw1 = rom_set.region("tc0100scn_1").unwrap_or(&[]);
                let raw2 = rom_set.region("tc0100scn_2").unwrap_or(raw1);
                let mut v = vec![
                    Tc0100Scn::new(decode_8x8_4bpp_packed_msb(raw1)),
                    Tc0100Scn::new(decode_8x8_4bpp_packed_msb(raw2)),
                ];
                for s in &mut v {
                    s.x_offset = 4;
                }
                v
            }
            _ => Vec::new(),
        };

        let pal_fmt = match kind {
            BoardKind::TaitoX | BoardKind::Othunder => PaletteFormat::Xrgb555,
            BoardKind::Rbisland if is_jumping => PaletteFormat::Xbgr444,
            _ => PaletteFormat::Xbgr555,
        };
        let pal_count = match kind {
            BoardKind::Ninjaw => 3,
            BoardKind::Warriorb => 2,
            _ => 1,
        };
        let pal = (0..pal_count).map(|_| Tc0110Pcr::new(0, pal_fmt)).collect();

        let (gfx_sprites, sprite_count, spritemap) = match kind {
            BoardKind::TaitoX => {
                let raw = rom_set.region("gfx1").unwrap_or(&[]);
                let g = decode_16x16_4quad_4plane(raw);
                let c = (g.len() / 256).max(1);
                (g, c, Vec::new())
            }
            BoardKind::Othunder => {
                let raw = assemble_64bit_words_region(rom_set, "sprites");
                let g = decode_taito_z_sprites(&raw, 8);
                let c = (g.len() / (16 * 8)).max(1);
                let sm_raw = rom_set.region("sprmap_rom").unwrap_or(&[]);
                let sm = (0..sm_raw.len() / 2)
                    .map(|i| u16::from_le_bytes([sm_raw[i * 2], sm_raw[i * 2 + 1]]))
                    .collect();
                (g, c, sm)
            }
            BoardKind::Darius => {
                let raw = rom_set.region("sprites").unwrap_or(&[]);
                let g = decode_16x16_4quad_4plane(raw);
                let c = (g.len() / 256).max(1);
                (g, c, Vec::new())
            }
            BoardKind::Ninjaw => {
                let raw = rom_set.region("sprites").unwrap_or(&[]);
                let g = decode_ninjaw_16x16(raw);
                let c = (g.len() / 256).max(1);
                (g, c, Vec::new())
            }
            BoardKind::Warriorb => {
                let raw = assemble_64bit_words_region(rom_set, "sprites");
                let g = decode_16x16_4bpp_packed_lsb(&raw);
                let c = (g.len() / 256).max(1);
                (g, c, Vec::new())
            }
            BoardKind::Rbisland if is_jumping => {
                let raw = rom_set.region("sprites").unwrap_or(&[]);
                let g = decode_16x16_4quad_4plane(raw);
                let c = (g.len() / 256).max(1);
                (g, c, Vec::new())
            }
            _ => (Vec::new(), 1, Vec::new()),
        };

        let (gfx_text, text_count) = if kind == BoardKind::Darius {
            let raw = rom_set.region("text").unwrap_or(&[]);
            let g = decode_darius_text_8x8(raw);
            let c = (g.len() / 64).max(1);
            (g, c)
        } else {
            (Vec::new(), 1)
        };

        let mut eeprom = Eeprom93c46::new(true);
        if let Some(eep_raw) = rom_set.region("eeprom") {
            eeprom.load(eep_raw);
        }

        let mut st = Self {
            kind,
            shortname: sn,
            sound_kind,
            m68k_clock_hz,
            z80_clock_hz,
            has_sub_68k,
            has_sub_z80,
            has_cchip,
            has_eeprom,
            is_jumping,
            is_opwolfb,
            gun_offs,
            is_syvalion,
            is_tetristh,
            is_dleague,
            is_warriorb_map,
            screen_w,
            screen_h,
            vis_x,
            vis_y,
            vblank_irq,
            main_rom,
            sub_rom,
            adpcm_prog: if kind == BoardKind::Darius {
                rom_set.region("adpcm").unwrap_or(&[]).to_vec()
            } else {
                Vec::new()
            },
            main_ram: vec![0u8; 0x1_4000],
            sub_ram: vec![0u8; 0x1_0000],
            shared_ram: vec![0u8; 0x1_0000],
            extra_ram: vec![0u8; 0x0_4000],
            spriteram: vec![0u16; 0x2000],
            fg_ram: if kind == BoardKind::Darius { vec![0u16; 0x4000] } else { Vec::new() },
            spritemap,
            gfx_sprites,
            sprite_count,
            gfx_text,
            text_count,
            x1_ylow: if kind == BoardKind::TaitoX { vec![0xFFu8; 0x300] } else { Vec::new() },
            x1_ctrl: [0xFF; 8],
            x1_code: if kind == BoardKind::TaitoX { vec![0xFFFFu16; 0x2000] } else { Vec::new() },
            volfied_vram: if kind == BoardKind::Volfied {
                vec![0u16; 0x4_0000]
            } else {
                Vec::new()
            },
            volfied_ctrl: 0,
            volfied_mask: 0xFFFF,
            volfied_pal: if kind == BoardKind::Volfied { vec![0u16; 0x2000] } else { Vec::new() },
            pc080,
            pc090,
            vco,
            scn,
            pal,
            syt: Tc0140Syt::new(),
            ioc: Tc0220Ioc::new(),
            cchip: CChipHle::new(cchip_game),
            cchip_eprom,
            eeprom,
            cpua_ctrl: 0xFF,
            sub_in_reset: false,
            coin_word: 0,
            sprite_ctrl: 0,
            sound_latch: 0,
            adc_latch: 0x80,
            adc_irq: false,
            adc_due: u64::MAX,
            cpua_now: 0,
            sub_z80_int: false,
            irq_vbl_a: false,
            irq_vbl_b: false,
            z80_reset_requested: false,
            syt_prev_nmi: false,
            opwolf_coin_prev: 0,
            opwolf_adpcm: Default::default(),
            opwolf_adpcm_rom: if kind == BoardKind::Opwolf {
                rom_set.region("adpcm").unwrap_or(&[]).to_vec()
            } else {
                Vec::new()
            },
            opwolf_vol: [0xFF; 4],
            opwolf_gain: [tc0060dca_gain(0xFF); 4],
            opwolf_adpcm_acc: 0,
            voice: Voice {
                rom: if kind == BoardKind::Rastan {
                    rom_set.region("adpcm").unwrap_or(&[]).to_vec()
                } else {
                    Vec::new()
                },
                ..Voice::default()
            },
            darius: DariusSound::default(),
            opnb_pan: opnb_pan_at_rest(kind),
            track_x: 0,
            track_y: 0,
            z80_rom,
            z80_ram: vec![0u8; 0x2000],
            z80_bank: 0,
            ym2610: Ym2610::new(),
            ym2151: Ym2151::new(),
            ym2203_a: Ym2203::new(),
            ym2203_b: Ym2203::new(),
            adpcm_a,
            adpcm_b,
            synth_cycle_rem: 0,
            last_z80_cycle: 0,
            render_audio: false,
            stereo_buf: Vec::with_capacity(2048),
            ports: Ports::find(E68K_PORTS, &E68K_PORT_TAGS, rom_set.desc.shortname)
                .or_else(|| Ports::find(E68K_PORTS, &E68K_PORT_TAGS, rom_set.desc.parent?)),
            input: FrameInput::default(),
            dsw_a: 0xFF,
            dsw_b: 0xFF,
        };
        st.apply_config(config);
        st.sync_ym2203_ports();
        st.update_cchip_inputs();
        Ok(st)
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        let idle = FrameInput::default();
        let (fallback_a, fallback_b) = match self.kind {
            BoardKind::Rbisland => (0xFE, 0xBF),
            BoardKind::Opwolf => (0xFF, 0x3F),
            BoardKind::Volfied => (0xFE, 0x7F),
            _ => (0xFF, 0xFF),
        };
        let def = |p: usize, fallback: u8| {
            self.ports.as_ref().filter(|t| t.has(p)).map_or(fallback, |t| t.read(p, &idle))
        };
        self.dsw_a = if config.dip_a != 0 { config.dip_a } else { def(0, fallback_a) };
        self.dsw_b = if config.dip_b != 0 { config.dip_b } else { def(1, fallback_b) };
        if config.free_play {
            self.dsw_a &= !0x30;
        }
    }

    fn reset(&mut self) {
        self.main_ram.fill(0);
        self.sub_ram.fill(0);
        self.shared_ram.fill(0);
        self.extra_ram.fill(0);
        self.spriteram.fill(0);
        self.fg_ram.fill(0);
        self.x1_ylow.fill(0xFF);
        self.x1_ctrl = [0xFF; 8];
        self.x1_code.fill(0xFFFF);
        self.volfied_vram.fill(0);
        self.volfied_ctrl = 0;
        self.volfied_mask = 0xFFFF;
        self.volfied_pal.fill(0);
        if let Some(ref mut p) = self.pc080 {
            p.reset();
        }
        if let Some(ref mut p) = self.pc090 {
            p.reset();
        }
        if let Some(ref mut v) = self.vco {
            v.reset();
        }
        for s in &mut self.scn {
            s.reset();
        }
        for p in &mut self.pal {
            p.reset();
        }
        self.syt.reset();
        self.ioc.reset();
        self.cchip.reset();
        self.eeprom.reset_bus();
        self.cpua_ctrl = 0xFF;
        self.sub_in_reset = false;
        self.coin_word = 0;
        self.sprite_ctrl = 0;
        self.sound_latch = 0;
        self.adc_latch = 0x80;
        self.adc_irq = false;
        self.adc_due = u64::MAX;
        self.irq_vbl_a = false;
        self.irq_vbl_b = false;
        self.z80_reset_requested = false;
        self.syt_prev_nmi = false;
        self.opwolf_coin_prev = 0;
        for v in &mut self.opwolf_adpcm {
            *v = OpwolfAdpcm::default();
            v.msm.set_reset(true);
        }
        self.opwolf_vol = [0xFF; 4];
        self.opwolf_gain = [tc0060dca_gain(0xFF); 4];
        self.opwolf_adpcm_acc = 0;
        self.voice.reset();
        self.darius = DariusSound::default();
        self.opnb_pan = opnb_pan_at_rest(self.kind);
        self.track_x = 0;
        self.track_y = 0;
        self.z80_ram.fill(0);
        self.z80_bank = 0;
        self.ym2610.reset();
        self.ym2151.reset();
        self.ym2203_a.reset();
        self.ym2203_b.reset();
        self.synth_cycle_rem = 0;
        self.last_z80_cycle = 0;
        self.stereo_buf.clear();
        self.sync_ym2203_ports();
        self.update_cchip_inputs();
    }

    fn sync_ym2203_ports(&mut self) {
        if self.kind == BoardKind::Volfied {
            self.ym2203_a.port_a_in = self.effective_dswa();
            self.ym2203_a.port_b_in = self.dsw_b;
        }
    }

    fn update_cchip_inputs(&mut self) {
        if !self.has_cchip {
            return;
        }
        let p1 = self.input.pads[0];
        let p2 = self.input.pads[1];
        self.cchip.asic_ram[1] = 0x01;
        match self.kind {
            BoardKind::Rbisland | BoardKind::Volfied => {
                // C-Chip shared RAM bank 0 (from audited MAME rbisland.cpp & volfied.cpp):
                // 0x003 (0x800007 / 0xF00007) = PA (START2=0x20, START1=0x40, SERVICE1=0x80 active LOW)
                // 0x004 (0x800009 / 0xF00009) = PB (COIN1=0x01, COIN2=0x02 active HIGH -> idle 0xFC)
                // 0x005 (0x80000B / 0xF0000B) = PC (P1 joystick + buttons active LOW)
                // 0x006 (0x80000D / 0xF0000D) = AD (P2 joystick + buttons active LOW)
                let mut pa = 0xFFu8;
                if p2.has(ArcadePad::START) {
                    pa &= !0x20;
                }
                if p1.has(ArcadePad::START) {
                    pa &= !0x40;
                }
                if p1.has(ArcadePad::SERVICE) || p2.has(ArcadePad::SERVICE) {
                    pa &= !0x80;
                }
                let mut pb = 0xFCu8;
                if p1.has(ArcadePad::COIN) {
                    pb |= 0x01;
                }
                if p2.has(ArcadePad::COIN) {
                    pb |= 0x02;
                }
                let mut pc = 0xFFu8;
                if self.kind == BoardKind::Volfied {
                    if p1.has(ArcadePad::UP) {
                        pc &= !0x04;
                    }
                    if p1.has(ArcadePad::DOWN) {
                        pc &= !0x08;
                    }
                }
                if p1.has(ArcadePad::LEFT) {
                    pc &= !0x10;
                }
                if p1.has(ArcadePad::RIGHT) {
                    pc &= !0x20;
                }
                if p1.has(ArcadePad::BTN1) {
                    pc &= !0x40;
                }
                if self.kind == BoardKind::Rbisland && p1.has(ArcadePad::BTN2) {
                    pc &= !0x80;
                }
                let mut ad = 0xFFu8;
                if self.kind == BoardKind::Rbisland {
                    if p2.has(ArcadePad::LEFT) {
                        ad &= !0x08;
                    }
                    if p2.has(ArcadePad::RIGHT) {
                        ad &= !0x10;
                    }
                    if p2.has(ArcadePad::BTN1) {
                        ad &= !0x20;
                    }
                    if p2.has(ArcadePad::BTN2) {
                        ad &= !0x40;
                    }
                } else {
                    if p2.has(ArcadePad::UP) {
                        ad &= !0x02;
                    }
                    if p2.has(ArcadePad::DOWN) {
                        ad &= !0x04;
                    }
                    if p2.has(ArcadePad::RIGHT) {
                        ad &= !0x10;
                    }
                    if p2.has(ArcadePad::BTN1) {
                        ad &= !0x20;
                    }
                    if p2.has(ArcadePad::LEFT) {
                        ad &= !0x80;
                    }
                }
                self.cchip.sram[0x003] = pa;
                self.cchip.sram[0x004] = pb;
                self.cchip.sram[0x005] = pc;
                self.cchip.sram[0x006] = ad;
                if self.kind == BoardKind::Volfied {
                    cchip_prog::volfied::frame(&mut self.cchip.sram, &self.cchip_eprom);
                } else if self.cchip.started() {
                    cchip_prog::rbisland::frame(&mut self.cchip.sram, &self.cchip_eprom);
                }
            }
            BoardKind::Opwolf => {
                // Opwolf C-Chip shared RAM bank 0:
                // 0x004 (0x0F0009) = IN0 (COIN1=0x01, COIN2=0x02 active HIGH -> idle 0xFC)
                // 0x005 (0x0F000B) = IN1 (BTN1/BTN2/SVC1/TILT/START1 active LOW)
                // 0x0FE..0x0FF (0x0F01FD..0x0F01FF) = 0xF7, 0x6E (user handshake word 0x6EF7)
                let (in0, in1) = (self.opwolf_in0(), self.opwolf_in1());
                let coin_bits = in0 & 0x03;
                let coin_edges = coin_bits & !self.opwolf_coin_prev;
                self.opwolf_coin_prev = coin_bits;
                if coin_edges != 0 {
                    let add = coin_edges.count_ones() as u8;
                    self.cchip.sram[0x053] = self.cchip.sram[0x053].saturating_add(add).min(9);
                }
                self.cchip.sram[0x004] = in0;
                self.cchip.sram[0x005] = in1;
                self.cchip.sram[0x0FE] = 0xF7;
                self.cchip.sram[0x0FF] = 0x6E;
                self.opwolf_cchip_step();
            }
            BoardKind::TaitoX => {
                // Superman C-Chip bank 0: 0x000 = PA (IN0), 0x001 = PB (IN1), 0x002 = AD (IN2),
                // 0x003 = PC output (coin counters/lockout written by 68000).
                let mut in2 = 0xFFu8;
                if p1.has(ArcadePad::COIN) {
                    in2 &= !0x01;
                }
                if p2.has(ArcadePad::COIN) {
                    in2 &= !0x02;
                }
                if p1.has(ArcadePad::SERVICE) || p2.has(ArcadePad::SERVICE) {
                    in2 &= !0x04;
                }
                self.cchip.sram[0x000] = self.player_byte(0);
                self.cchip.sram[0x001] = self.player_byte(1);
                self.cchip.sram[0x002] = in2;
            }
            _ => {}
        }
    }

    /// Operation Wolf asks for a level's data by setting the level in `0x1B` and clearing
    /// `0x7A`; the C-Chip copies that level's 0x199-byte table to `0x200` and sets `0x7A`. The
    /// tables are in the set's own C-Chip EPROM (`b20-18.73`), one every 0x19A bytes from
    /// `0x0CC5` for levels 0-7 (found with `cabemu-dev rom-find` against the tables `opwolfb`'s
    /// sub CPU copies, whose levels 1-7 match them byte for byte but one).
    /// The C-Chip's work between levels, as `opwolfb`'s sub CPU (the bootleg's replacement for
    /// it) does it at the shared RAM: while `0x34` is 0 or 1 it clears the level's state bytes;
    /// `0x64` and `0x66` (acknowledges) always; with no enemies left (`0x1C`-`0x1F`) it sets
    /// `0x32` (on level 6 only once `0x27` is 1); and it answers `0x0E` = 1 with `0xFD` and
    /// `0x61` = 4; it also sets the difficulty's play parameters ([`OPWOLF_DIFFICULTY`]).
    fn opwolf_cchip_step(&mut self) {
        let ram = &mut self.cchip.sram;
        if matches!(ram[0x034], 0 | 1) {
            for a in [0x76, 0x75, 0x74, 0x72, 0x71, 0x70, 0x2B, 0x30, 0x31, 0x32, 0x27] {
                ram[a] = 0;
            }
        }
        ram[0x064] = 0;
        ram[0x066] = 0;
        if ram[0x02C] == 0 && ram[0x015] != 0 {
            let [a, b, c, d] = OPWOLF_DIFFICULTY[usize::from(ram[0x015] & 3)];
            (ram[0x02C], ram[0x077], ram[0x025], ram[0x026]) = (a, b, c, d);
        }
        if ram[0x01C..0x020].iter().all(|&v| v == 0) && (ram[0x01B] != 6 || ram[0x027] == 1) {
            ram[0x032] = 1;
        }
        if ram[0x00E] == 1 {
            ram[0x00E] = 0xFD;
            ram[0x061] = 4;
        }
        self.opwolf_level_data();
    }

    fn opwolf_level_data(&mut self) {
        const TABLES: usize = 0x0CC5;
        const STRIDE: usize = 0x19A;
        const LEN: usize = 0x199;
        let level = usize::from(self.cchip.sram[0x01B] & 0x0F);
        if self.cchip.sram[0x07A] != 0 || level == 0 {
            return;
        }
        let at = TABLES + level.min(7) * STRIDE;
        if let Some(table) = self.cchip_eprom.get(at..at + LEN) {
            self.cchip.sram[0x200..0x200 + LEN].copy_from_slice(table);
            self.cchip.sram[0x07A] = 1;
        }
    }

    fn effective_dswa(&self) -> u8 {
        let mut d = self.dsw_a;
        if self.input.service_active || self.input.pads[0].has(ArcadePad::TEST) {
            d &= !0x04;
        }
        d
    }

    fn player_byte(&self, player: usize) -> u8 {
        if let Some(p) = self.ports.as_ref().filter(|p| player < 2 && p.has(2 + player)) {
            return p.read(2 + player, &self.input);
        }
        let p = self.input.pads[player];
        let mut v = 0xFFu8;
        if p.has(ArcadePad::UP) {
            v &= !0x01;
        }
        if p.has(ArcadePad::DOWN) {
            v &= !0x02;
        }
        if p.has(ArcadePad::LEFT) {
            v &= !0x04;
        }
        if p.has(ArcadePad::RIGHT) {
            v &= !0x08;
        }
        if p.has(ArcadePad::BTN1) || (player == 0 && self.input.pointer.left) {
            v &= !0x10;
        }
        if p.has(ArcadePad::BTN2) || (player == 0 && self.input.pointer.right) {
            v &= !0x20;
        }
        if p.has(ArcadePad::BTN3) {
            v &= !0x40;
        }
        if p.has(ArcadePad::START) {
            v &= !0x80;
        }
        v
    }

    /// Operation Wolf's `IN0`: coins active high, the rest idle (`0xFC`, MAME `opwolf.cpp`).
    fn opwolf_in0(&self) -> u8 {
        let mut in0 = 0xFCu8;
        if self.input.pads[0].has(ArcadePad::COIN) {
            in0 |= 0x01;
        }
        if self.input.pads[1].has(ArcadePad::COIN) {
            in0 |= 0x02;
        }
        in0
    }

    /// Operation Wolf's `IN1`: trigger, grenade, service, tilt and start, active low.
    fn opwolf_in1(&self) -> u8 {
        let mut in1 = 0xFFu8;
        if self.input.guns[0].fire {
            in1 &= !0x01;
        }
        if self.input.guns[0].second {
            in1 &= !0x02;
        }
        if self.input.pads[0].has(ArcadePad::SERVICE) {
            in1 &= !0x04;
        }
        if self.input.pads[0].has(ArcadePad::START) {
            in1 &= !0x10;
        }
        in1
    }

    fn coin_sys_byte(&self) -> u8 {
        if let Some(p) = self.ports.as_ref().filter(|p| p.has(4)) {
            return p.read(4, &self.input);
        }
        let p1 = self.input.pads[0];
        let p2 = self.input.pads[1];
        let mut v = 0xFFu8;
        if p1.has(ArcadePad::SERVICE) || p2.has(ArcadePad::SERVICE) {
            v &= !0x02;
        }
        if p1.has(ArcadePad::COIN) {
            v &= !0x04;
        }
        if p2.has(ArcadePad::COIN) {
            v &= !0x08;
        }
        if p1.has(ArcadePad::START) {
            v &= !0x10;
        }
        if p2.has(ArcadePad::START) {
            v &= !0x20;
        }
        v
    }

    fn read_ioc(&self, offset: usize) -> u8 {
        let p1 = self.input.pads[0];
        let p2 = self.input.pads[1];
        match self.kind {
            BoardKind::Othunder => {
                // TC0220IOC: port 2 = IN0 (coins/starts active LOW), port 3 = EEPROM DO << 7,
                // port 7 = IN2 (P1/P2 gun trigger & grenade buttons active LOW).
                let mut in0 = 0xFFu8;
                if p2.has(ArcadePad::COIN) {
                    in0 &= !0x04;
                }
                if p1.has(ArcadePad::COIN) {
                    in0 &= !0x08;
                }
                if p1.has(ArcadePad::SERVICE) || p2.has(ArcadePad::SERVICE) {
                    in0 &= !0x10;
                }
                if p1.has(ArcadePad::START) {
                    in0 &= !0x40;
                }
                if p2.has(ArcadePad::START) {
                    in0 &= !0x80;
                }
                let eep = if self.eeprom.output() { 0x80 } else { 0x00 };
                let mut in2 = 0xFFu8;
                let guns = &self.input.guns;
                for (p, (fire, grenade)) in [(0x01, 0x04), (0x02, 0x08)].into_iter().enumerate() {
                    if guns[p].fire {
                        in2 &= !fire;
                    }
                    if guns[p].second {
                        in2 &= !grenade;
                    }
                }
                self.ioc.read(offset, self.effective_dswa(), self.dsw_b, in0, eep, in2)
            }
            BoardKind::Warriorb => {
                // TC0510NIO: port 2 = IN0 (SVC1/TILT/COIN1/COIN2/START1/START2 active LOW),
                // port 3 = IN1 (dual P1/P2 UDLR active LOW), port 7 = IN2 (0x08 Freeze ACTIVE_HIGH -> idle 0xF7).
                let mut in0 = 0xFFu8;
                if p1.has(ArcadePad::SERVICE) || p2.has(ArcadePad::SERVICE) {
                    in0 &= !0x01;
                }
                if p1.has(ArcadePad::COIN) {
                    in0 &= !0x04;
                }
                if p2.has(ArcadePad::COIN) {
                    in0 &= !0x08;
                }
                if p1.has(ArcadePad::START) {
                    in0 &= !0x10;
                }
                if p2.has(ArcadePad::START) {
                    in0 &= !0x20;
                }
                let mut in1 = 0xFFu8;
                if p1.has(ArcadePad::UP) {
                    in1 &= !0x01;
                }
                if p1.has(ArcadePad::DOWN) {
                    in1 &= !0x02;
                }
                if p1.has(ArcadePad::LEFT) {
                    in1 &= !0x04;
                }
                if p1.has(ArcadePad::RIGHT) {
                    in1 &= !0x08;
                }
                if p2.has(ArcadePad::UP) {
                    in1 &= !0x10;
                }
                if p2.has(ArcadePad::DOWN) {
                    in1 &= !0x20;
                }
                if p2.has(ArcadePad::LEFT) {
                    in1 &= !0x40;
                }
                if p2.has(ArcadePad::RIGHT) {
                    in1 &= !0x80;
                }
                let mut in2 = 0xF7u8;
                if p1.has(ArcadePad::BTN1) {
                    in2 &= !0x10;
                }
                if p1.has(ArcadePad::BTN2) {
                    in2 &= !0x20;
                }
                if p2.has(ArcadePad::BTN1) {
                    in2 &= !0x40;
                }
                if p2.has(ArcadePad::BTN2) {
                    in2 &= !0x80;
                }
                self.ioc.read(offset, self.effective_dswa(), self.dsw_b, in0, in1, in2)
            }
            BoardKind::TaitoH if self.is_dleague => {
                // dleague uses TC0220IOC: IN0 is all ACTIVE_LOW (idle 0xFF),
                // IN1 is dual P1/P2 UDLR, IN2 is P1/P2 BTN1/BTN2.
                let mut in0 = 0xFFu8;
                if p1.has(ArcadePad::SERVICE) || p2.has(ArcadePad::SERVICE) {
                    in0 &= !0x01;
                }
                if p1.has(ArcadePad::COIN) {
                    in0 &= !0x04;
                }
                if p2.has(ArcadePad::COIN) {
                    in0 &= !0x08;
                }
                if p1.has(ArcadePad::START) {
                    in0 &= !0x10;
                }
                if p2.has(ArcadePad::START) {
                    in0 &= !0x20;
                }
                let mut in1 = 0xFFu8;
                if p1.has(ArcadePad::UP) {
                    in1 &= !0x01;
                }
                if p1.has(ArcadePad::DOWN) {
                    in1 &= !0x02;
                }
                if p1.has(ArcadePad::LEFT) {
                    in1 &= !0x04;
                }
                if p1.has(ArcadePad::RIGHT) {
                    in1 &= !0x08;
                }
                if p2.has(ArcadePad::UP) {
                    in1 &= !0x10;
                }
                if p2.has(ArcadePad::DOWN) {
                    in1 &= !0x20;
                }
                if p2.has(ArcadePad::LEFT) {
                    in1 &= !0x40;
                }
                if p2.has(ArcadePad::RIGHT) {
                    in1 &= !0x80;
                }
                let mut in2 = 0xFFu8;
                if p1.has(ArcadePad::BTN1) {
                    in2 &= !0x01;
                }
                if p1.has(ArcadePad::BTN2) {
                    in2 &= !0x02;
                }
                if p2.has(ArcadePad::BTN1) {
                    in2 &= !0x04;
                }
                if p2.has(ArcadePad::BTN2) {
                    in2 &= !0x08;
                }
                self.ioc.read(offset, self.effective_dswa(), self.dsw_b, in0, in1, in2)
            }
            _ => self.ioc.read(
                offset,
                self.effective_dswa(),
                self.dsw_b,
                self.player_byte(0),
                self.player_byte(1),
                self.coin_sys_byte(),
            ),
        }
    }

    fn read_tc0040(&self, offset: usize) -> u8 {
        if self.is_syvalion && (offset & 1) == 0 {
            match self.ioc.port {
                0x08 => return self.track_x,
                0x09 => return self.track_y,
                0x0A..=0x0F => return 0x00,
                _ => {}
            }
        }
        let p1 = self.input.pads[0];
        let p2 = self.input.pads[1];
        let (in0, in1, in2) = match self.kind {
            BoardKind::TaitoH => {
                if self.is_dleague {
                    // dleague uses TC0220IOC: IN0 is all ACTIVE_LOW (idle 0xFF).
                    let mut i0 = 0xFFu8;
                    if p1.has(ArcadePad::SERVICE) || p2.has(ArcadePad::SERVICE) {
                        i0 &= !0x01;
                    }
                    if p1.has(ArcadePad::COIN) {
                        i0 &= !0x04;
                    }
                    if p2.has(ArcadePad::COIN) {
                        i0 &= !0x08;
                    }
                    if p1.has(ArcadePad::START) {
                        i0 &= !0x10;
                    }
                    if p2.has(ArcadePad::START) {
                        i0 &= !0x20;
                    }
                    let mut i1 = 0xFFu8;
                    if p1.has(ArcadePad::UP) {
                        i1 &= !0x01;
                    }
                    if p1.has(ArcadePad::DOWN) {
                        i1 &= !0x02;
                    }
                    if p1.has(ArcadePad::LEFT) {
                        i1 &= !0x04;
                    }
                    if p1.has(ArcadePad::RIGHT) {
                        i1 &= !0x08;
                    }
                    if p2.has(ArcadePad::UP) {
                        i1 &= !0x10;
                    }
                    if p2.has(ArcadePad::DOWN) {
                        i1 &= !0x20;
                    }
                    if p2.has(ArcadePad::LEFT) {
                        i1 &= !0x40;
                    }
                    if p2.has(ArcadePad::RIGHT) {
                        i1 &= !0x80;
                    }
                    let mut i2 = 0xFFu8;
                    if p1.has(ArcadePad::BTN1) {
                        i2 &= !0x01;
                    }
                    if p1.has(ArcadePad::BTN2) {
                        i2 &= !0x02;
                    }
                    if p2.has(ArcadePad::BTN1) {
                        i2 &= !0x04;
                    }
                    if p2.has(ArcadePad::BTN2) {
                        i2 &= !0x08;
                    }
                    (i0, i1, i2)
                } else {
                    // syvalion / recordbr / tetristh: IN0 coins (0x04, 0x08) are ACTIVE_HIGH (idle 0xF3).
                    let mut i0 = 0xF3u8;
                    if p1.has(ArcadePad::COIN) {
                        i0 |= 0x04;
                    }
                    if p2.has(ArcadePad::COIN) {
                        i0 |= 0x08;
                    }
                    if p1.has(ArcadePad::SERVICE) || p2.has(ArcadePad::SERVICE) {
                        i0 &= !0x10;
                    }
                    if self.is_syvalion {
                        if p1.has(ArcadePad::START) {
                            i0 &= !0x40;
                        }
                        if p2.has(ArcadePad::START) {
                            i0 &= !0x80;
                        }
                        let mut i1 = 0xFFu8;
                        if p2.has(ArcadePad::BTN1) {
                            i1 &= !0x01;
                        }
                        if p1.has(ArcadePad::BTN1) || self.input.pointer.left {
                            i1 &= !0x10;
                        }
                        (i0, i1, 0xFF)
                    } else if self.is_tetristh {
                        let mut i1 = 0xFFu8;
                        if p1.has(ArcadePad::START) {
                            i1 &= !0x01;
                        }
                        if p2.has(ArcadePad::START) {
                            i1 &= !0x02;
                        }
                        if p1.has(ArcadePad::BTN1) {
                            i1 &= !0x04;
                        }
                        if p2.has(ArcadePad::BTN1) {
                            i1 &= !0x08;
                        }
                        let mut i2 = 0xFFu8;
                        if p1.has(ArcadePad::UP) {
                            i2 &= !0x01;
                        }
                        if p1.has(ArcadePad::DOWN) {
                            i2 &= !0x02;
                        }
                        if p1.has(ArcadePad::LEFT) {
                            i2 &= !0x04;
                        }
                        if p1.has(ArcadePad::RIGHT) {
                            i2 &= !0x08;
                        }
                        if p2.has(ArcadePad::UP) {
                            i2 &= !0x10;
                        }
                        if p2.has(ArcadePad::DOWN) {
                            i2 &= !0x20;
                        }
                        if p2.has(ArcadePad::LEFT) {
                            i2 &= !0x40;
                        }
                        if p2.has(ArcadePad::RIGHT) {
                            i2 &= !0x80;
                        }
                        (i0, i1, i2)
                    } else {
                        // recordbr / gogold
                        let mut i1 = 0xFFu8;
                        if p1.has(ArcadePad::START) {
                            i1 &= !0x01;
                        }
                        if p2.has(ArcadePad::START) {
                            i1 &= !0x02;
                        }
                        let mut i2 = 0xFFu8;
                        if p1.has(ArcadePad::BTN1) {
                            i2 &= !0x01;
                        }
                        if p1.has(ArcadePad::BTN2) {
                            i2 &= !0x02;
                        }
                        if p1.has(ArcadePad::BTN3) {
                            i2 &= !0x04;
                        }
                        if p2.has(ArcadePad::BTN1) {
                            i2 &= !0x10;
                        }
                        if p2.has(ArcadePad::BTN2) {
                            i2 &= !0x20;
                        }
                        if p2.has(ArcadePad::BTN3) {
                            i2 &= !0x40;
                        }
                        (i0, i1, i2)
                    }
                }
            }
            BoardKind::Ninjaw => {
                // IN0: 0x01 (must be 0!), 0x04 COIN1, 0x08 COIN2, 0x10 Freeze ALL ACTIVE_HIGH -> idle 0xE2.
                let mut i0 = 0xE2u8;
                if p1.has(ArcadePad::COIN) {
                    i0 |= 0x04;
                }
                if p2.has(ArcadePad::COIN) {
                    i0 |= 0x08;
                }
                // IN1: dual P1/P2 UDRL active LOW.
                let mut i1 = 0xFFu8;
                if p1.has(ArcadePad::UP) {
                    i1 &= !0x01;
                }
                if p1.has(ArcadePad::DOWN) {
                    i1 &= !0x02;
                }
                if p1.has(ArcadePad::RIGHT) {
                    i1 &= !0x04;
                }
                if p1.has(ArcadePad::LEFT) {
                    i1 &= !0x08;
                }
                if p2.has(ArcadePad::UP) {
                    i1 &= !0x10;
                }
                if p2.has(ArcadePad::DOWN) {
                    i1 &= !0x20;
                }
                if p2.has(ArcadePad::RIGHT) {
                    i1 &= !0x40;
                }
                if p2.has(ArcadePad::LEFT) {
                    i1 &= !0x80;
                }
                // IN2: SVC1/TILT/START1/START2/P1B1/P1B2/P2B1/P2B2 active LOW.
                let mut i2 = 0xFFu8;
                if p1.has(ArcadePad::SERVICE) || p2.has(ArcadePad::SERVICE) {
                    i2 &= !0x01;
                }
                if p1.has(ArcadePad::START) {
                    i2 &= !0x04;
                }
                if p2.has(ArcadePad::START) {
                    i2 &= !0x08;
                }
                if p1.has(ArcadePad::BTN1) {
                    i2 &= !0x10;
                }
                if p1.has(ArcadePad::BTN2) {
                    i2 &= !0x20;
                }
                if p2.has(ArcadePad::BTN1) {
                    i2 &= !0x40;
                }
                if p2.has(ArcadePad::BTN2) {
                    i2 &= !0x80;
                }
                (i0, i1, i2)
            }
            _ => (self.player_byte(0), self.player_byte(1), self.coin_sys_byte()),
        };
        self.ioc.read_tc0040(offset, self.effective_dswa(), self.dsw_b, in0, in1, in2)
    }

    #[inline]
    fn read_be(mem: &[u8], off: usize) -> u16 {
        let i = off % mem.len().max(2);
        u16::from_be_bytes([
            mem.get(i).copied().unwrap_or(0xFF),
            mem.get(i + 1).copied().unwrap_or(0xFF),
        ])
    }

    #[inline]
    fn write_be(mem: &mut [u8], off: usize, data: u16, mask: u16) {
        if off + 1 >= mem.len() {
            return;
        }
        if (mask & 0xFF00) != 0 {
            mem[off] = (data >> 8) as u8;
        }
        if (mask & 0x00FF) != 0 {
            mem[off + 1] = data as u8;
        }
    }

    fn write_syt_lo(&mut self, byte_off: u32, data: u16, mask: u16) {
        if (mask & 0x00FF) == 0 {
            return;
        }
        let b = data as u8;
        if (byte_off & 2) == 0 {
            self.syt.master_port_w(b);
        } else if self.syt.master_comm_w(b) {
            self.z80_reset_requested = true;
        }
    }

    fn read_syt_lo(&mut self, byte_off: u32) -> u16 {
        if (byte_off & 2) != 0 { u16::from(self.syt.master_comm_r()) } else { 0xFFFF }
    }

    fn read_cpua_word(&mut self, addr: u32) -> u16 {
        let a = addr & 0x00FF_FFFE;
        if a < self.main_rom.len() as u32
            && !(self.kind == BoardKind::Opwolf && (0x0F_0000..=0x0F_FFFE).contains(&a))
        {
            return Self::read_be(&self.main_rom, a as usize);
        }
        match self.kind {
            BoardKind::Rastan => match a {
                0x10_C000..=0x10_FFFE => Self::read_be(&self.main_ram, (a - 0x10_C000) as usize),
                0x20_0000..=0x20_0FFE => self.pal[0].direct_r(((a - 0x20_0000) >> 1) as usize),
                0x39_0000 => u16::from(self.player_byte(0)),
                0x39_0002 => u16::from(self.player_byte(1)),
                0x39_0004 => 0x008F,
                0x39_0006 => {
                    let p1 = self.input.pads[0];
                    let p2 = self.input.pads[1];
                    let mut v = 0x1Fu8;
                    if p1.has(ArcadePad::SERVICE) || p2.has(ArcadePad::SERVICE) {
                        v &= !0x01;
                    }
                    if p1.has(ArcadePad::START) {
                        v &= !0x08;
                    }
                    if p2.has(ArcadePad::START) {
                        v &= !0x10;
                    }
                    if p1.has(ArcadePad::COIN) {
                        v |= 0x20;
                    }
                    if p2.has(ArcadePad::COIN) {
                        v |= 0x40;
                    }
                    u16::from(v)
                }
                0x39_0008 => u16::from(self.effective_dswa()),
                0x39_000A => u16::from(self.dsw_b),
                0x3E_0000..=0x3E_0002 => self.read_syt_lo(a - 0x3E_0000),
                0xC0_0000..=0xC0_FFFE => {
                    self.pc080.as_ref().map_or(0, |p| p.ram_r(((a - 0xC0_0000) >> 1) as usize))
                }
                0xD0_0000..=0xD0_3FFE => {
                    self.pc090.as_ref().map_or(0, |p| p.word_r(((a - 0xD0_0000) >> 1) as usize))
                }
                _ => 0xFFFF,
            },
            BoardKind::TaitoX => match a {
                0x50_0000..=0x50_000E => match (a - 0x50_0000) >> 1 {
                    0 => u16::from(self.effective_dswa() & 0x0F),
                    1 => u16::from((self.effective_dswa() >> 4) & 0x0F),
                    2 => u16::from(self.dsw_b & 0x0F),
                    3 => u16::from((self.dsw_b >> 4) & 0x0F),
                    _ => 0,
                },
                0x80_0000..=0x80_0002 => self.read_syt_lo(a - 0x80_0000),
                0x90_0000..=0x90_07FE if self.has_cchip => {
                    u16::from(self.cchip.mem68_r(((a - 0x90_0000) >> 1) as usize))
                }
                0x90_0800..=0x90_0FFE if self.has_cchip => {
                    u16::from(self.cchip.asic_r(((a - 0x90_0800) >> 1) as usize))
                }
                0x90_0000..=0x90_000E if !self.has_cchip => match (a - 0x90_0000) >> 1 {
                    0 => u16::from(self.player_byte(0)),
                    1 => u16::from(self.player_byte(1)),
                    2 => u16::from(self.coin_sys_byte()),
                    _ => 0,
                },
                0xB0_0000..=0xB0_0FFE => self.pal[0].direct_r(((a - 0xB0_0000) >> 1) as usize),
                0xD0_0000..=0xD0_05FE => {
                    let i = ((a - 0xD0_0000) >> 1) as usize;
                    u16::from(self.x1_ylow.get(i).copied().unwrap_or(0))
                }
                0xD0_0600..=0xD0_0606 => {
                    u16::from(self.x1_ctrl[((a - 0xD0_0600) >> 1) as usize & 7])
                }
                0xE0_0000..=0xE0_3FFE => {
                    self.x1_code.get(((a - 0xE0_0000) >> 1) as usize).copied().unwrap_or(0)
                }
                0xF0_0000..=0xF0_3FFE => Self::read_be(&self.main_ram, (a - 0xF0_0000) as usize),
                _ => 0xFFFF,
            },
            BoardKind::TaitoH => match a {
                0x10_0000..=0x11_FFFE => {
                    Self::read_be(&self.main_ram, ((a - 0x10_0000) & 0xFFFF) as usize)
                }
                0x20_0000..=0x20_000E if self.is_dleague => {
                    u16::from(self.read_ioc(((a - 0x20_0000) >> 1) as usize))
                }
                0x20_0000..=0x20_0002 if self.is_tetristh => self.read_syt_lo(a - 0x20_0000),
                0x20_0000..=0x20_0002 => {
                    u16::from(self.read_tc0040(((a - 0x20_0000) >> 1) as usize))
                }
                0x30_0000..=0x30_0002 if self.is_tetristh => {
                    u16::from(self.read_tc0040(((a - 0x30_0000) >> 1) as usize))
                }
                0x30_0000..=0x30_0002 => self.read_syt_lo(a - 0x30_0000),
                0x40_0000..=0x42_0FFE => {
                    self.vco.as_ref().map_or(0, |v| v.word_r(((a - 0x40_0000) >> 1) as usize))
                }
                0x43_0000 => 0,
                0x50_0800..=0x50_0FFE => self.pal[0].direct_r(((a - 0x50_0800) >> 1) as usize),
                _ => 0xFFFF,
            },
            BoardKind::Rbisland => {
                if self.is_jumping {
                    match a {
                        0x10_C000..=0x10_FFFE => {
                            Self::read_be(&self.main_ram, (a - 0x10_C000) as usize)
                        }
                        0x20_0000..=0x20_0FFE => {
                            self.pal[0].direct_r(((a - 0x20_0000) >> 1) as usize)
                        }
                        0x20_1000..=0x20_3FFE => {
                            Self::read_be(&self.extra_ram, (a - 0x20_1000) as usize)
                        }
                        0x40_0000 => u16::from(self.effective_dswa()),
                        0x40_0002 => u16::from(self.dsw_b),
                        0x40_1000 => u16::from(self.player_byte(0)),
                        0x40_1002 => u16::from(self.player_byte(1)),
                        0x44_0000..=0x44_07FE => self
                            .spriteram
                            .get(((a - 0x44_0000) >> 1) as usize)
                            .copied()
                            .unwrap_or(0),
                        0xC0_0000..=0xC0_FFFE => self
                            .pc080
                            .as_ref()
                            .map_or(0, |p| p.ram_r(((a - 0xC0_0000) >> 1) as usize)),
                        0xD0_0000..=0xD0_1FFE => {
                            Self::read_be(&self.shared_ram, (a - 0xD0_0000) as usize)
                        }
                        _ => 0xFFFF,
                    }
                } else {
                    match a {
                        0x10_C000..=0x10_FFFE => {
                            Self::read_be(&self.main_ram, (a - 0x10_C000) as usize)
                        }
                        0x20_0000..=0x20_0FFE => {
                            self.pal[0].direct_r(((a - 0x20_0000) >> 1) as usize)
                        }
                        0x20_1000..=0x20_3FFE => {
                            Self::read_be(&self.extra_ram, (a - 0x20_1000) as usize)
                        }
                        0x39_0000..=0x39_0002 => u16::from(self.effective_dswa()),
                        0x3B_0000..=0x3B_0002 => u16::from(self.dsw_b),
                        0x3E_0000..=0x3E_0002 => self.read_syt_lo(a - 0x3E_0000),
                        0x80_0000..=0x80_07FE => {
                            u16::from(self.cchip.mem68_r(((a - 0x80_0000) >> 1) as usize))
                        }
                        0x80_0800..=0x80_0FFE => {
                            u16::from(self.cchip.asic_r(((a - 0x80_0800) >> 1) as usize))
                        }
                        0xC0_0000..=0xC0_FFFE => self
                            .pc080
                            .as_ref()
                            .map_or(0, |p| p.ram_r(((a - 0xC0_0000) >> 1) as usize)),
                        0xD0_0000..=0xD0_3FFE => self
                            .pc090
                            .as_ref()
                            .map_or(0, |p| p.word_r(((a - 0xD0_0000) >> 1) as usize)),
                        _ => 0xFFFF,
                    }
                }
            }
            BoardKind::Opwolf => match a {
                0x0F_0000..=0x0F_FFFE => {
                    let off = ((a & 0x0FFF) >> 1) as usize;
                    if self.is_opwolfb {
                        u16::from(self.shared_ram[off & 0x7FF])
                    } else if off < 0x400 {
                        u16::from(self.cchip.mem68_r(off))
                    } else {
                        u16::from(self.cchip.asic_r(off - 0x400))
                    }
                }
                0x10_0000..=0x10_7FFE => Self::read_be(&self.main_ram, (a - 0x10_0000) as usize),
                0x20_0000..=0x20_0FFE => self.pal[0].direct_r(((a - 0x20_0000) >> 1) as usize),
                0x38_0000 => u16::from(self.effective_dswa()),
                0x38_0002 => u16::from(self.dsw_b),
                // The gun's beam position: picture column plus 0x15, 8-bit row less 0x24, plus
                // the set's offsets (`gun_x_r` / `gun_y_r` in MAME `opwolf.cpp`).
                0x3A_0000 => {
                    let x = self.input.guns[0].scale_x(0, 319) + 0x15 + self.gun_offs.0;
                    0xFE00 | (x as u16 & 0x1FF)
                }
                0x3A_0002 => {
                    let y = self.input.guns[0].scale_y(0, 255) - 0x24 + self.gun_offs.1;
                    0xFE00 | (y as u16 & 0x1FF)
                }
                0x3E_0000..=0x3E_0002 => {
                    if (a & 2) != 0 {
                        u16::from(self.syt.master_comm_r()) << 8
                    } else {
                        0xFFFF
                    }
                }
                0xC0_0000..=0xC0_FFFE => {
                    self.pc080.as_ref().map_or(0, |p| p.ram_r(((a - 0xC0_0000) >> 1) as usize))
                }
                0xD0_0000..=0xD0_3FFE => {
                    self.pc090.as_ref().map_or(0, |p| p.word_r(((a - 0xD0_0000) >> 1) as usize))
                }
                _ => 0xFFFF,
            },
            BoardKind::Othunder => match a {
                0x08_0000..=0x08_FFFE => Self::read_be(&self.main_ram, (a - 0x08_0000) as usize),
                0x09_0000..=0x09_000E => u16::from(self.read_ioc(((a - 0x09_0000) >> 1) as usize)),
                0x10_0000..=0x10_0006 => self.pal[0].word_r(((a - 0x10_0000) >> 1) as usize),
                0x20_0000..=0x20_FFFE => self.scn[0].ram_r(((a - 0x20_0000) >> 1) as usize),
                0x22_0000..=0x22_000E => self.scn[0].ctrl_r(((a - 0x22_0000) >> 1) as usize),
                0x30_0000..=0x30_0002 => self.read_syt_lo(a - 0x30_0000),
                0x40_0000..=0x40_05FE => {
                    self.spriteram.get(((a - 0x40_0000) >> 1) as usize).copied().unwrap_or(0)
                }
                0x50_0000..=0x50_0006 => u16::from(self.adc_latch),
                _ => 0xFFFF,
            },
            BoardKind::Volfied => match a {
                0x10_0000..=0x10_3FFE => Self::read_be(&self.main_ram, (a - 0x10_0000) as usize),
                0x20_0000..=0x20_3FFE => {
                    self.pc090.as_ref().map_or(0, |p| p.word_r(((a - 0x20_0000) >> 1) as usize))
                }
                0x40_0000..=0x47_FFFE => {
                    self.volfied_vram.get(((a - 0x40_0000) >> 1) as usize).copied().unwrap_or(0)
                }
                0x50_0000..=0x50_3FFE => {
                    self.volfied_pal.get(((a - 0x50_0000) >> 1) as usize).copied().unwrap_or(0)
                }
                0xD0_0000 => 0x0060,
                0xE0_0000..=0xE0_0002 => self.read_syt_lo(a - 0xE0_0000),
                0xF0_0000..=0xF0_07FE => {
                    u16::from(self.cchip.mem68_r(((a - 0xF0_0000) >> 1) as usize))
                }
                0xF0_0800..=0xF0_0FFE => {
                    u16::from(self.cchip.asic_r(((a - 0xF0_0800) >> 1) as usize))
                }
                _ => 0xFFFF,
            },
            BoardKind::Darius => match a {
                0x08_0000..=0x08_FFFE => Self::read_be(&self.main_ram, (a - 0x08_0000) as usize),
                0x0B_0000 => 0,
                0xC0_0000..=0xC0_0002 => self.read_syt_lo(a - 0xC0_0000),
                0xC0_0008 => u16::from(self.player_byte(0)),
                0xC0_000A => u16::from(self.player_byte(1)),
                0xC0_000C => {
                    let p1 = self.input.pads[0];
                    let p2 = self.input.pads[1];
                    let mut v = 0xFCu8;
                    if p1.has(ArcadePad::COIN) {
                        v |= 0x01;
                    }
                    if p2.has(ArcadePad::COIN) {
                        v |= 0x02;
                    }
                    if p1.has(ArcadePad::START) {
                        v &= !0x04;
                    }
                    if p2.has(ArcadePad::START) {
                        v &= !0x08;
                    }
                    if p1.has(ArcadePad::SERVICE) || p2.has(ArcadePad::SERVICE) {
                        v &= !0x10;
                    }
                    u16::from(v)
                }
                0xC0_000E => self.coin_word,
                0xC0_0010 => (u16::from(self.dsw_b) << 8) | u16::from(self.effective_dswa()),
                0xD0_0000..=0xD0_FFFE => {
                    self.pc080.as_ref().map_or(0, |p| p.ram_r(((a - 0xD0_0000) >> 1) as usize))
                }
                0xD8_0000..=0xD8_0FFE => self.pal[0].direct_r(((a - 0xD8_0000) >> 1) as usize),
                0xE0_0100..=0xE0_0FFE => {
                    self.spriteram.get(((a - 0xE0_0100) >> 1) as usize).copied().unwrap_or(0)
                }
                0xE0_1000..=0xE0_2FFE => Self::read_be(&self.shared_ram, (a - 0xE0_1000) as usize),
                0xE0_8000..=0xE0_FFFE => {
                    self.fg_ram.get(((a - 0xE0_8000) >> 1) as usize).copied().unwrap_or(0)
                }
                0xE1_0000..=0xE1_0FFE => Self::read_be(&self.extra_ram, (a - 0xE1_0000) as usize),
                _ => 0xFFFF,
            },
            BoardKind::Ninjaw => match a {
                0x0C_0000..=0x0C_FFFE => Self::read_be(&self.main_ram, (a - 0x0C_0000) as usize),
                0x20_0000..=0x20_0002 => {
                    u16::from(self.read_tc0040(((a - 0x20_0000) >> 1) as usize))
                }
                0x22_0000..=0x22_0002 => self.read_syt_lo(a - 0x22_0000),
                0x24_0000..=0x24_FFFE => Self::read_be(&self.shared_ram, (a - 0x24_0000) as usize),
                0x26_0000..=0x26_3FFE => {
                    self.spriteram.get(((a - 0x26_0000) >> 1) as usize).copied().unwrap_or(0)
                }
                0x28_0000..=0x29_3FFE => self.scn[0].ram_r(((a - 0x28_0000) >> 1) as usize),
                0x2A_0000..=0x2A_000E => self.scn[0].ctrl_r(((a - 0x2A_0000) >> 1) as usize),
                0x2C_0000..=0x2D_3FFE => self.scn[1].ram_r(((a - 0x2C_0000) >> 1) as usize),
                0x2E_0000..=0x2E_000E => self.scn[1].ctrl_r(((a - 0x2E_0000) >> 1) as usize),
                0x30_0000..=0x31_3FFE => self.scn[2].ram_r(((a - 0x30_0000) >> 1) as usize),
                0x32_0000..=0x32_000E => self.scn[2].ctrl_r(((a - 0x32_0000) >> 1) as usize),
                0x34_0000..=0x34_0006 => self.pal[0].word_r(((a - 0x34_0000) >> 1) as usize),
                0x35_0000..=0x35_0006 => self.pal[1].word_r(((a - 0x35_0000) >> 1) as usize),
                0x36_0000..=0x36_0006 => self.pal[2].word_r(((a - 0x36_0000) >> 1) as usize),
                _ => 0xFFFF,
            },
            BoardKind::Warriorb => {
                if self.is_warriorb_map {
                    match a {
                        0x20_0000..=0x21_3FFE => {
                            Self::read_be(&self.main_ram, (a - 0x20_0000) as usize)
                        }
                        0x30_0000..=0x31_3FFE => self.scn[0].ram_r(((a - 0x30_0000) >> 1) as usize),
                        0x32_0000..=0x32_000E => {
                            self.scn[0].ctrl_r(((a - 0x32_0000) >> 1) as usize)
                        }
                        0x34_0000..=0x35_3FFE => self.scn[1].ram_r(((a - 0x34_0000) >> 1) as usize),
                        0x36_0000..=0x36_000E => {
                            self.scn[1].ctrl_r(((a - 0x36_0000) >> 1) as usize)
                        }
                        0x40_0000..=0x40_0006 => {
                            self.pal[0].word_r(((a - 0x40_0000) >> 1) as usize)
                        }
                        0x42_0000..=0x42_0006 => {
                            self.pal[1].word_r(((a - 0x42_0000) >> 1) as usize)
                        }
                        0x60_0000..=0x60_13FE => self
                            .spriteram
                            .get(((a - 0x60_0000) >> 1) as usize)
                            .copied()
                            .unwrap_or(0),
                        0x80_0000..=0x80_000E => {
                            u16::from(self.read_ioc(((a - 0x80_0000) >> 1) as usize))
                        }
                        0x83_0000..=0x83_0002 => self.read_syt_lo(a - 0x83_0000),
                        _ => 0xFFFF,
                    }
                } else {
                    match a {
                        0x10_0000..=0x10_FFFE => {
                            Self::read_be(&self.main_ram, (a - 0x10_0000) as usize)
                        }
                        0x20_0000..=0x21_3FFE => self.scn[0].ram_r(((a - 0x20_0000) >> 1) as usize),
                        0x22_0000..=0x22_000E => {
                            self.scn[0].ctrl_r(((a - 0x22_0000) >> 1) as usize)
                        }
                        0x24_0000..=0x25_3FFE => self.scn[1].ram_r(((a - 0x24_0000) >> 1) as usize),
                        0x26_0000..=0x26_000E => {
                            self.scn[1].ctrl_r(((a - 0x26_0000) >> 1) as usize)
                        }
                        0x40_0000..=0x40_0006 => {
                            self.pal[0].word_r(((a - 0x40_0000) >> 1) as usize)
                        }
                        0x42_0000..=0x42_0006 => {
                            self.pal[1].word_r(((a - 0x42_0000) >> 1) as usize)
                        }
                        0x60_0000..=0x60_13FE => self
                            .spriteram
                            .get(((a - 0x60_0000) >> 1) as usize)
                            .copied()
                            .unwrap_or(0),
                        0x80_0000..=0x80_000E => {
                            u16::from(self.read_ioc(((a - 0x80_0000) >> 1) as usize))
                        }
                        0x83_0000..=0x83_0002 => self.read_syt_lo(a - 0x83_0000),
                        _ => 0xFFFF,
                    }
                }
            }
        }
    }

    fn write_cpua_word(&mut self, addr: u32, data: u16, mask: u16) {
        let a = addr & 0x00FF_FFFE;
        match self.kind {
            BoardKind::Rastan => match a {
                0x10_C000..=0x10_FFFE => {
                    Self::write_be(&mut self.main_ram, (a - 0x10_C000) as usize, data, mask);
                }
                0x20_0000..=0x20_0FFE => {
                    self.pal[0].direct_w(((a - 0x20_0000) >> 1) as usize, data, mask);
                }
                0x38_0000 => {
                    self.sprite_ctrl = data;
                    if let Some(ref mut oj) = self.pc090 {
                        oj.sprite_ctrl = data;
                    }
                }
                0x3E_0000..=0x3E_0002 => self.write_syt_lo(a - 0x3E_0000, data, mask),
                0xC0_0000..=0xC0_FFFE => {
                    if let Some(ref mut p) = self.pc080 {
                        p.ram_w(((a - 0xC0_0000) >> 1) as usize, data, mask);
                    }
                }
                0xC2_0000..=0xC2_0002 => {
                    if let Some(ref mut p) = self.pc080 {
                        p.yscroll_w(((a - 0xC2_0000) >> 1) as usize, data, mask);
                    }
                }
                0xC4_0000..=0xC4_0002 => {
                    if let Some(ref mut p) = self.pc080 {
                        p.xscroll_w(((a - 0xC4_0000) >> 1) as usize, data, mask);
                    }
                }
                0xC5_0000..=0xC5_0002 => {
                    if let Some(ref mut p) = self.pc080 {
                        p.ctrl_w(((a - 0xC5_0000) >> 1) as usize, data, mask);
                    }
                }
                0xD0_0000..=0xD0_3FFE => {
                    if let Some(ref mut p) = self.pc090 {
                        p.word_w(((a - 0xD0_0000) >> 1) as usize, data, mask);
                    }
                }
                _ => {}
            },
            BoardKind::TaitoX => match a {
                0x80_0000..=0x80_0002 => self.write_syt_lo(a - 0x80_0000, data, mask),
                0x90_0000..=0x90_07FE if self.has_cchip && (mask & 0x00FF) != 0 => {
                    let off = ((a - 0x90_0000) >> 1) as usize;
                    let b = data as u8;
                    self.cchip.mem68_w(off, b);
                    // Superman boot handshake in C-Chip bank 2: responds "GWK" when 68000 writes 0x34 at offset 2,
                    // and populates bank 1 with the 256-byte 68000 sound-queue routine from cchip_eprom.
                    if self.cchip.bank == 2 && off == 2 && b == 0x34 {
                        self.cchip.sram[0x800] = b'G';
                        self.cchip.sram[0x801] = b'W';
                        self.cchip.sram[0x802] = b'K';
                        const PROLOGUE: [u8; 8] = [0x4E, 0x56, 0x00, 0x00, 0x48, 0xE7, 0x01, 0x00];
                        if let Some(pos) =
                            self.cchip_eprom.windows(PROLOGUE.len()).position(|w| w == PROLOGUE)
                        {
                            let end = (pos + 0x100).min(self.cchip_eprom.len());
                            let len = end - pos;
                            self.cchip.sram[0x400..0x400 + len]
                                .copy_from_slice(&self.cchip_eprom[pos..end]);
                        }
                    }
                }
                0x90_0800..=0x90_0FFE if self.has_cchip && (mask & 0x00FF) != 0 => {
                    self.cchip.asic68_w(((a - 0x90_0800) >> 1) as usize, data as u8);
                }
                0xB0_0000..=0xB0_0FFE => {
                    self.pal[0].direct_w(((a - 0xB0_0000) >> 1) as usize, data, mask);
                }
                0xD0_0000..=0xD0_05FE if (mask & 0x00FF) != 0 => {
                    let i = ((a - 0xD0_0000) >> 1) as usize;
                    if let Some(slot) = self.x1_ylow.get_mut(i) {
                        *slot = data as u8;
                    }
                }
                0xD0_0600..=0xD0_0606 if (mask & 0x00FF) != 0 => {
                    self.x1_ctrl[((a - 0xD0_0600) >> 1) as usize & 7] = data as u8;
                }
                0xE0_0000..=0xE0_3FFE => {
                    let i = ((a - 0xE0_0000) >> 1) as usize;
                    if let Some(slot) = self.x1_code.get_mut(i) {
                        *slot = (*slot & !mask) | (data & mask);
                    }
                }
                0xF0_0000..=0xF0_3FFE => {
                    Self::write_be(&mut self.main_ram, (a - 0xF0_0000) as usize, data, mask);
                }
                _ => {}
            },
            BoardKind::TaitoH => match a {
                0x10_0000..=0x11_FFFE => {
                    Self::write_be(
                        &mut self.main_ram,
                        ((a - 0x10_0000) & 0xFFFF) as usize,
                        data,
                        mask,
                    );
                }
                0x20_0000..=0x20_000E if self.is_dleague && (mask & 0x00FF) != 0 => {
                    self.ioc.write(((a - 0x20_0000) >> 1) as usize, data as u8);
                }
                0x20_0000..=0x20_0002 if self.is_tetristh => {
                    self.write_syt_lo(a - 0x20_0000, data, mask);
                }
                0x20_0000..=0x20_0002 if (mask & 0x00FF) != 0 => {
                    self.ioc.write_tc0040(((a - 0x20_0000) >> 1) as usize, data as u8);
                }
                0x30_0000..=0x30_0002 if self.is_tetristh && (mask & 0x00FF) != 0 => {
                    self.ioc.write_tc0040(((a - 0x30_0000) >> 1) as usize, data as u8);
                }
                0x30_0000..=0x30_0002 => self.write_syt_lo(a - 0x30_0000, data, mask),
                0x40_0000..=0x42_0FFE => {
                    if let Some(ref mut v) = self.vco {
                        v.word_w(((a - 0x40_0000) >> 1) as usize, data, mask);
                    }
                }
                0x50_0800..=0x50_0FFE => {
                    self.pal[0].direct_w(((a - 0x50_0800) >> 1) as usize, data, mask);
                }
                _ => {}
            },
            BoardKind::Rbisland => {
                if self.is_jumping {
                    match a {
                        0x10_C000..=0x10_FFFE => {
                            Self::write_be(
                                &mut self.main_ram,
                                (a - 0x10_C000) as usize,
                                data,
                                mask,
                            );
                        }
                        0x20_0000..=0x20_0FFE => {
                            self.pal[0].direct_w(((a - 0x20_0000) >> 1) as usize, data, mask);
                        }
                        0x20_1000..=0x20_3FFE => {
                            Self::write_be(
                                &mut self.extra_ram,
                                (a - 0x20_1000) as usize,
                                data,
                                mask,
                            );
                        }
                        0x3A_0000 if (mask & 0x00FF) != 0 => self.sprite_ctrl = data & 0xFF,
                        0x40_0006 if (mask & 0x00FF) != 0 => self.sound_latch = data as u8,
                        0x43_0000..=0x43_0002 => {
                            if let Some(ref mut p) = self.pc080 {
                                p.yscroll_w(((a - 0x43_0000) >> 1) as usize, data, mask);
                            }
                        }
                        0x44_0000..=0x44_07FE => {
                            let i = ((a - 0x44_0000) >> 1) as usize;
                            self.spriteram[i] = (self.spriteram[i] & !mask) | (data & mask);
                        }
                        0xC0_0000..=0xC0_FFFE => {
                            if let Some(ref mut p) = self.pc080 {
                                p.ram_w(((a - 0xC0_0000) >> 1) as usize, data, mask);
                            }
                        }
                        0xC4_0000..=0xC4_0002 => {
                            if let Some(ref mut p) = self.pc080 {
                                p.xscroll_w(((a - 0xC4_0000) >> 1) as usize, data, mask);
                            }
                        }
                        0xD0_0000..=0xD0_1FFE => {
                            Self::write_be(
                                &mut self.shared_ram,
                                (a - 0xD0_0000) as usize,
                                data,
                                mask,
                            );
                        }
                        _ => {}
                    }
                } else {
                    match a {
                        0x10_C000..=0x10_FFFE => {
                            Self::write_be(
                                &mut self.main_ram,
                                (a - 0x10_C000) as usize,
                                data,
                                mask,
                            );
                        }
                        0x20_0000..=0x20_0FFE => {
                            self.pal[0].direct_w(((a - 0x20_0000) >> 1) as usize, data, mask);
                        }
                        0x20_1000..=0x20_3FFE => {
                            Self::write_be(
                                &mut self.extra_ram,
                                (a - 0x20_1000) as usize,
                                data,
                                mask,
                            );
                        }
                        0x3A_0000 => {
                            self.sprite_ctrl = data;
                            if let Some(ref mut oj) = self.pc090 {
                                oj.sprite_ctrl = data;
                            }
                        }
                        0x3E_0000..=0x3E_0002 => self.write_syt_lo(a - 0x3E_0000, data, mask),
                        0x80_0000..=0x80_07FE if (mask & 0x00FF) != 0 => {
                            self.cchip.mem68_w(((a - 0x80_0000) >> 1) as usize, data as u8);
                        }
                        0x80_0800..=0x80_0FFE if (mask & 0x00FF) != 0 => {
                            let off = ((a - 0x80_0800) >> 1) as usize;
                            if off == 1 && data & 2 != 0 && !self.cchip.started() {
                                self.cchip.start();
                                cchip_prog::rbisland::boot(&mut self.cchip.sram, &self.cchip_eprom);
                            }
                            self.cchip.asic68_w(((a - 0x80_0800) >> 1) as usize, data as u8);
                        }
                        0xC0_0000..=0xC0_FFFE => {
                            if let Some(ref mut p) = self.pc080 {
                                p.ram_w(((a - 0xC0_0000) >> 1) as usize, data, mask);
                            }
                        }
                        0xC2_0000..=0xC2_0002 => {
                            if let Some(ref mut p) = self.pc080 {
                                p.yscroll_w(((a - 0xC2_0000) >> 1) as usize, data, mask);
                            }
                        }
                        0xC4_0000..=0xC4_0002 => {
                            if let Some(ref mut p) = self.pc080 {
                                p.xscroll_w(((a - 0xC4_0000) >> 1) as usize, data, mask);
                            }
                        }
                        0xC5_0000..=0xC5_0002 => {
                            if let Some(ref mut p) = self.pc080 {
                                p.ctrl_w(((a - 0xC5_0000) >> 1) as usize, data, mask);
                            }
                        }
                        0xD0_0000..=0xD0_3FFE => {
                            if let Some(ref mut p) = self.pc090 {
                                p.word_w(((a - 0xD0_0000) >> 1) as usize, data, mask);
                            }
                        }
                        _ => {}
                    }
                }
            }
            BoardKind::Opwolf => match a {
                0x0F_0000..=0x0F_FFFE if (mask & 0x00FF) != 0 => {
                    let off = ((a & 0x0FFF) >> 1) as usize;
                    if self.is_opwolfb {
                        self.shared_ram[off & 0x7FF] = data as u8;
                    } else if off < 0x400 {
                        self.cchip.mem68_w(off, data as u8);
                    } else {
                        self.cchip.asic68_w(off - 0x400, data as u8);
                    }
                }
                0x10_0000..=0x10_7FFE => {
                    Self::write_be(&mut self.main_ram, (a - 0x10_0000) as usize, data, mask);
                }
                0x20_0000..=0x20_0FFE => {
                    self.pal[0].direct_w(((a - 0x20_0000) >> 1) as usize, data, mask);
                }
                0x38_0000..=0x38_0002 => {
                    self.sprite_ctrl = data;
                    if let Some(ref mut oj) = self.pc090 {
                        oj.sprite_ctrl = data;
                    }
                }
                0x3E_0000..=0x3E_0002 if (mask & 0xFF00) != 0 => {
                    let b = (data >> 8) as u8;
                    if (a & 2) == 0 {
                        self.syt.master_port_w(b);
                    } else if self.syt.master_comm_w(b) {
                        self.z80_reset_requested = true;
                    }
                }
                0xC0_0000..=0xC0_FFFE => {
                    if let Some(ref mut p) = self.pc080 {
                        p.ram_w(((a - 0xC0_0000) >> 1) as usize, data, mask);
                    }
                }
                0xC2_0000..=0xC2_0002 => {
                    if let Some(ref mut p) = self.pc080 {
                        p.yscroll_w(((a - 0xC2_0000) >> 1) as usize, data, mask);
                    }
                }
                0xC4_0000..=0xC4_0002 => {
                    if let Some(ref mut p) = self.pc080 {
                        p.xscroll_w(((a - 0xC4_0000) >> 1) as usize, data, mask);
                    }
                }
                0xC5_0000..=0xC5_0002 => {
                    if let Some(ref mut p) = self.pc080 {
                        p.ctrl_w(((a - 0xC5_0000) >> 1) as usize, data, mask);
                    }
                }
                0xD0_0000..=0xD0_3FFE => {
                    if let Some(ref mut p) = self.pc090 {
                        p.word_w(((a - 0xD0_0000) >> 1) as usize, data, mask);
                    }
                }
                _ => {}
            },
            BoardKind::Othunder => match a {
                0x08_0000..=0x08_FFFE => {
                    Self::write_be(&mut self.main_ram, (a - 0x08_0000) as usize, data, mask);
                }
                0x09_0000..=0x09_000E if (mask & 0x00FF) != 0 => {
                    let off = ((a - 0x09_0000) >> 1) as usize;
                    let b = data as u8;
                    self.ioc.write(off, b);
                    if off == 3 {
                        self.eeprom.wire((b & 0x10) != 0, (b & 0x20) != 0, (b & 0x40) != 0);
                    }
                }
                0x10_0000..=0x10_0006 => self.pal[0].word_w(((a - 0x10_0000) >> 1) as usize, data),
                0x20_0000..=0x20_FFFE => {
                    self.scn[0].ram_w(((a - 0x20_0000) >> 1) as usize, data, mask);
                }
                0x22_0000..=0x22_000E => {
                    self.scn[0].ctrl_w(((a - 0x22_0000) >> 1) as usize, data, mask);
                }
                0x30_0000..=0x30_0002 => self.write_syt_lo(a - 0x30_0000, data, mask),
                0x40_0000..=0x40_05FE => {
                    let i = ((a - 0x40_0000) >> 1) as usize;
                    self.spriteram[i] = (self.spriteram[i] & !mask) | (data & mask);
                }
                0x50_0000..=0x50_0006 if (mask & 0x00FF) != 0 => {
                    let ch = ((a - 0x50_0000) >> 1) as u8 & 3;
                    // Potentiometer guns: X falls to the right (`PORT_REVERSE` in MAME `othunder.cpp`);
                    // Y rises down the picture, with impacts on the row aimed at in this picture.
                    let g = self.input.guns[usize::from(ch >> 1)];
                    self.adc_latch =
                        if ch & 1 == 0 { g.scale_x(255, 0) as u8 } else { g.scale_y(0, 255) as u8 };
                    self.adc_due = self.cpua_now + ADC0808_CONVERSION_CYCLES;
                }
                0x60_0000 => self.irq_vbl_a = false,
                0x60_0002 => self.adc_irq = false,
                _ => {}
            },
            BoardKind::Volfied => match a {
                0x10_0000..=0x10_3FFE => {
                    Self::write_be(&mut self.main_ram, (a - 0x10_0000) as usize, data, mask);
                }
                0x20_0000..=0x20_3FFE => {
                    if let Some(ref mut p) = self.pc090 {
                        p.word_w(((a - 0x20_0000) >> 1) as usize, data, mask);
                    }
                }
                0x40_0000..=0x47_FFFE => {
                    let i = ((a - 0x40_0000) >> 1) as usize;
                    let eff_mask = mask & self.volfied_mask;
                    if let Some(slot) = self.volfied_vram.get_mut(i) {
                        *slot = (*slot & !eff_mask) | (data & eff_mask);
                    }
                }
                0x50_0000..=0x50_3FFE => {
                    let i = ((a - 0x50_0000) >> 1) as usize;
                    if let Some(slot) = self.volfied_pal.get_mut(i) {
                        *slot = (*slot & !mask) | (data & mask);
                    }
                }
                0x60_0000 => self.volfied_mask = (self.volfied_mask & !mask) | (data & mask),
                0x70_0000 => {
                    self.sprite_ctrl = data;
                    if let Some(ref mut oj) = self.pc090 {
                        oj.sprite_ctrl = data;
                    }
                }
                0xD0_0000 => self.volfied_ctrl = (self.volfied_ctrl & !mask) | (data & mask),
                0xE0_0000..=0xE0_0002 => self.write_syt_lo(a - 0xE0_0000, data, mask),
                0xF0_0000..=0xF0_07FE if (mask & 0x00FF) != 0 => {
                    self.cchip.mem68_w(((a - 0xF0_0000) >> 1) as usize, data as u8);
                }
                0xF0_0800..=0xF0_0FFE if (mask & 0x00FF) != 0 => {
                    self.cchip.asic68_w(((a - 0xF0_0800) >> 1) as usize, data as u8);
                }
                _ => {}
            },
            BoardKind::Darius => match a {
                0x08_0000..=0x08_FFFE => {
                    Self::write_be(&mut self.main_ram, (a - 0x08_0000) as usize, data, mask);
                }
                0x0A_0000 => {
                    let b = if (data & 0xFF00) != 0 && (data & 0x00FF) == 0 {
                        (data >> 8) as u8
                    } else {
                        data as u8
                    };
                    self.cpua_ctrl = b;
                    self.sub_in_reset = (b & 0x01) == 0;
                }
                0xC0_0000..=0xC0_0002 => self.write_syt_lo(a - 0xC0_0000, data, mask),
                0xC0_0060 => self.coin_word = data,
                0xD0_0000..=0xD0_FFFE => {
                    if let Some(ref mut p) = self.pc080 {
                        p.ram_w(((a - 0xD0_0000) >> 1) as usize, data, mask);
                    }
                }
                0xD2_0000..=0xD2_0002 => {
                    if let Some(ref mut p) = self.pc080 {
                        p.yscroll_w(((a - 0xD2_0000) >> 1) as usize, data, mask);
                    }
                }
                0xD4_0000..=0xD4_0002 => {
                    if let Some(ref mut p) = self.pc080 {
                        p.xscroll_w(((a - 0xD4_0000) >> 1) as usize, data, mask);
                    }
                }
                0xD5_0000..=0xD5_0002 => {
                    if let Some(ref mut p) = self.pc080 {
                        p.ctrl_w(((a - 0xD5_0000) >> 1) as usize, data, mask);
                    }
                }
                0xD8_0000..=0xD8_0FFE => {
                    self.pal[0].direct_w(((a - 0xD8_0000) >> 1) as usize, data, mask);
                }
                0xE0_0100..=0xE0_0FFE => {
                    let i = ((a - 0xE0_0100) >> 1) as usize;
                    self.spriteram[i] = (self.spriteram[i] & !mask) | (data & mask);
                }
                0xE0_1000..=0xE0_2FFE => {
                    Self::write_be(&mut self.shared_ram, (a - 0xE0_1000) as usize, data, mask);
                }
                0xE0_8000..=0xE0_FFFE => {
                    let i = ((a - 0xE0_8000) >> 1) as usize;
                    if let Some(slot) = self.fg_ram.get_mut(i) {
                        *slot = (*slot & !mask) | (data & mask);
                    }
                }
                0xE1_0000..=0xE1_0FFE => {
                    Self::write_be(&mut self.extra_ram, (a - 0xE1_0000) as usize, data, mask);
                }
                _ => {}
            },
            BoardKind::Ninjaw => match a {
                0x0C_0000..=0x0C_FFFE => {
                    Self::write_be(&mut self.main_ram, (a - 0x0C_0000) as usize, data, mask);
                }
                0x20_0000..=0x20_0002 if (mask & 0x00FF) != 0 => {
                    self.ioc.write_tc0040(((a - 0x20_0000) >> 1) as usize, data as u8);
                }
                0x21_0000 => {
                    let b = if (data & 0xFF00) != 0 && (data & 0x00FF) == 0 {
                        (data >> 8) as u8
                    } else {
                        data as u8
                    };
                    self.cpua_ctrl = b;
                    self.sub_in_reset = (b & 0x01) == 0;
                }
                0x22_0000..=0x22_0002 => self.write_syt_lo(a - 0x22_0000, data, mask),
                0x24_0000..=0x24_FFFE => {
                    Self::write_be(&mut self.shared_ram, (a - 0x24_0000) as usize, data, mask);
                }
                0x26_0000..=0x26_3FFE => {
                    let i = ((a - 0x26_0000) >> 1) as usize;
                    self.spriteram[i] = (self.spriteram[i] & !mask) | (data & mask);
                }
                0x28_0000..=0x29_3FFE => {
                    let off = ((a - 0x28_0000) >> 1) as usize;
                    for s in &mut self.scn {
                        s.ram_w(off, data, mask);
                    }
                }
                0x2A_0000..=0x2A_000E => {
                    self.scn[0].ctrl_w(((a - 0x2A_0000) >> 1) as usize, data, mask);
                }
                0x2C_0000..=0x2D_3FFE => {
                    self.scn[1].ram_w(((a - 0x2C_0000) >> 1) as usize, data, mask);
                }
                0x2E_0000..=0x2E_000E => {
                    self.scn[1].ctrl_w(((a - 0x2E_0000) >> 1) as usize, data, mask);
                }
                0x30_0000..=0x31_3FFE => {
                    self.scn[2].ram_w(((a - 0x30_0000) >> 1) as usize, data, mask);
                }
                0x32_0000..=0x32_000E => {
                    self.scn[2].ctrl_w(((a - 0x32_0000) >> 1) as usize, data, mask);
                }
                0x34_0000..=0x34_0006 => self.pal[0].word_w(((a - 0x34_0000) >> 1) as usize, data),
                0x35_0000..=0x35_0006 => self.pal[1].word_w(((a - 0x35_0000) >> 1) as usize, data),
                0x36_0000..=0x36_0006 => self.pal[2].word_w(((a - 0x36_0000) >> 1) as usize, data),
                _ => {}
            },
            BoardKind::Warriorb => {
                if self.is_warriorb_map {
                    match a {
                        0x20_0000..=0x21_3FFE => {
                            Self::write_be(
                                &mut self.main_ram,
                                (a - 0x20_0000) as usize,
                                data,
                                mask,
                            );
                        }
                        0x30_0000..=0x31_3FFE => {
                            let off = ((a - 0x30_0000) >> 1) as usize;
                            for s in &mut self.scn {
                                s.ram_w(off, data, mask);
                            }
                        }
                        0x32_0000..=0x32_000E => {
                            self.scn[0].ctrl_w(((a - 0x32_0000) >> 1) as usize, data, mask);
                        }
                        0x34_0000..=0x35_3FFE => {
                            self.scn[1].ram_w(((a - 0x34_0000) >> 1) as usize, data, mask);
                        }
                        0x36_0000..=0x36_000E => {
                            self.scn[1].ctrl_w(((a - 0x36_0000) >> 1) as usize, data, mask);
                        }
                        0x40_0000..=0x40_0006 => {
                            self.pal[0].word_w(((a - 0x40_0000) >> 1) as usize, data);
                        }
                        0x42_0000..=0x42_0006 => {
                            self.pal[1].word_w(((a - 0x42_0000) >> 1) as usize, data);
                        }
                        0x60_0000..=0x60_13FE => {
                            let i = ((a - 0x60_0000) >> 1) as usize;
                            self.spriteram[i] = (self.spriteram[i] & !mask) | (data & mask);
                        }
                        0x80_0000..=0x80_000E if (mask & 0x00FF) != 0 => {
                            self.ioc.write(((a - 0x80_0000) >> 1) as usize, data as u8);
                        }
                        0x83_0000..=0x83_0002 => self.write_syt_lo(a - 0x83_0000, data, mask),
                        _ => {}
                    }
                } else {
                    match a {
                        0x10_0000..=0x10_FFFE => {
                            Self::write_be(
                                &mut self.main_ram,
                                (a - 0x10_0000) as usize,
                                data,
                                mask,
                            );
                        }
                        0x20_0000..=0x21_3FFE => {
                            let off = ((a - 0x20_0000) >> 1) as usize;
                            for s in &mut self.scn {
                                s.ram_w(off, data, mask);
                            }
                        }
                        0x22_0000..=0x22_000E => {
                            self.scn[0].ctrl_w(((a - 0x22_0000) >> 1) as usize, data, mask);
                        }
                        0x24_0000..=0x25_3FFE => {
                            self.scn[1].ram_w(((a - 0x24_0000) >> 1) as usize, data, mask);
                        }
                        0x26_0000..=0x26_000E => {
                            self.scn[1].ctrl_w(((a - 0x26_0000) >> 1) as usize, data, mask);
                        }
                        0x40_0000..=0x40_0006 => {
                            self.pal[0].word_w(((a - 0x40_0000) >> 1) as usize, data);
                        }
                        0x42_0000..=0x42_0006 => {
                            self.pal[1].word_w(((a - 0x42_0000) >> 1) as usize, data);
                        }
                        0x60_0000..=0x60_13FE => {
                            let i = ((a - 0x60_0000) >> 1) as usize;
                            self.spriteram[i] = (self.spriteram[i] & !mask) | (data & mask);
                        }
                        0x80_0000..=0x80_000E if (mask & 0x00FF) != 0 => {
                            self.ioc.write(((a - 0x80_0000) >> 1) as usize, data as u8);
                        }
                        0x83_0000..=0x83_0002 => self.write_syt_lo(a - 0x83_0000, data, mask),
                        _ => {}
                    }
                }
            }
        }
    }

    fn read_cpub_word(&mut self, addr: u32) -> u16 {
        let a = addr & 0x00FF_FFFE;
        if a < self.sub_rom.len() as u32 && !(self.kind == BoardKind::Darius && a >= 0x04_0000) {
            return Self::read_be(&self.sub_rom, a as usize);
        }
        match self.kind {
            BoardKind::Darius => match a {
                0x04_0000..=0x04_FFFE => Self::read_be(&self.sub_ram, (a - 0x04_0000) as usize),
                0xD8_0000..=0xD8_0FFE => self.pal[0].direct_r(((a - 0xD8_0000) >> 1) as usize),
                0xE0_0100..=0xE0_0FFE => {
                    self.spriteram.get(((a - 0xE0_0100) >> 1) as usize).copied().unwrap_or(0)
                }
                0xE0_1000..=0xE0_2FFE => Self::read_be(&self.shared_ram, (a - 0xE0_1000) as usize),
                0xE0_8000..=0xE0_FFFE => {
                    self.fg_ram.get(((a - 0xE0_8000) >> 1) as usize).copied().unwrap_or(0)
                }
                _ => 0xFFFF,
            },
            BoardKind::Ninjaw => match a {
                0x08_0000..=0x08_FFFE => Self::read_be(&self.sub_ram, (a - 0x08_0000) as usize),
                0x20_0000..=0x20_0002 => {
                    u16::from(self.read_tc0040(((a - 0x20_0000) >> 1) as usize))
                }
                0x24_0000..=0x24_FFFE => Self::read_be(&self.shared_ram, (a - 0x24_0000) as usize),
                0x26_0000..=0x26_3FFE => {
                    self.spriteram.get(((a - 0x26_0000) >> 1) as usize).copied().unwrap_or(0)
                }
                0x28_0000..=0x29_3FFE => self.scn[0].ram_r(((a - 0x28_0000) >> 1) as usize),
                0x34_0000..=0x34_0006 => self.pal[0].word_r(((a - 0x34_0000) >> 1) as usize),
                0x35_0000..=0x35_0006 => self.pal[1].word_r(((a - 0x35_0000) >> 1) as usize),
                0x36_0000..=0x36_0006 => self.pal[2].word_r(((a - 0x36_0000) >> 1) as usize),
                _ => 0xFFFF,
            },
            _ => 0xFFFF,
        }
    }

    fn write_cpub_word(&mut self, addr: u32, data: u16, mask: u16) {
        let a = addr & 0x00FF_FFFE;
        match self.kind {
            BoardKind::Darius => match a {
                0x04_0000..=0x04_FFFE => {
                    Self::write_be(&mut self.sub_ram, (a - 0x04_0000) as usize, data, mask);
                }
                0xD8_0000..=0xD8_0FFE => {
                    self.pal[0].direct_w(((a - 0xD8_0000) >> 1) as usize, data, mask);
                }
                0xE0_0100..=0xE0_0FFE => {
                    let i = ((a - 0xE0_0100) >> 1) as usize;
                    self.spriteram[i] = (self.spriteram[i] & !mask) | (data & mask);
                }
                0xE0_1000..=0xE0_2FFE => {
                    Self::write_be(&mut self.shared_ram, (a - 0xE0_1000) as usize, data, mask);
                }
                0xE0_8000..=0xE0_FFFE => {
                    let i = ((a - 0xE0_8000) >> 1) as usize;
                    if let Some(slot) = self.fg_ram.get_mut(i) {
                        *slot = (*slot & !mask) | (data & mask);
                    }
                }
                _ => {}
            },
            BoardKind::Ninjaw => match a {
                0x08_0000..=0x08_FFFE => {
                    Self::write_be(&mut self.sub_ram, (a - 0x08_0000) as usize, data, mask);
                }
                0x20_0000..=0x20_0002 if (mask & 0x00FF) != 0 => {
                    self.ioc.write_tc0040(((a - 0x20_0000) >> 1) as usize, data as u8);
                }
                0x24_0000..=0x24_FFFE => {
                    Self::write_be(&mut self.shared_ram, (a - 0x24_0000) as usize, data, mask);
                }
                0x26_0000..=0x26_3FFE => {
                    let i = ((a - 0x26_0000) >> 1) as usize;
                    self.spriteram[i] = (self.spriteram[i] & !mask) | (data & mask);
                }
                0x28_0000..=0x29_3FFE => {
                    let off = ((a - 0x28_0000) >> 1) as usize;
                    for s in &mut self.scn {
                        s.ram_w(off, data, mask);
                    }
                }
                0x34_0000..=0x34_0006 => self.pal[0].word_w(((a - 0x34_0000) >> 1) as usize, data),
                0x35_0000..=0x35_0006 => self.pal[1].word_w(((a - 0x35_0000) >> 1) as usize, data),
                0x36_0000..=0x36_0006 => self.pal[2].word_w(((a - 0x36_0000) >> 1) as usize, data),
                _ => {}
            },
            _ => {}
        }
    }

    fn set_opwolf_vol(&mut self, which: usize, v: u8) {
        self.opwolf_vol[which] = v;
        self.opwolf_gain[which] = tc0060dca_gain(v);
    }

    /// Clocks Operation Wolf's ADPCM voices for one 62.5 kHz YM2151 sample (8 kHz voices).
    fn step_opwolf_adpcm(&mut self) {
        self.opwolf_adpcm_acc += 8_000;
        while self.opwolf_adpcm_acc >= 62_500 {
            self.opwolf_adpcm_acc -= 62_500;
            for v in &mut self.opwolf_adpcm {
                v.clock(&self.opwolf_adpcm_rom);
            }
        }
    }

    /// Operation Wolf's mix (MAME `opwolf.cpp`): both YM2151 outputs at 0.35 and the two voices
    /// through the first TC0060DCA go to both inputs of the second, whose gains are the master
    /// left and right. A voice at full scale is half of full scale (MAME `msm5205.cpp`: signal
    /// / 4096). At half size, as all of [`Self::stereo_buf`].
    fn opwolf_mix(&self, (l, r): (i16, i16)) -> (i16, i16) {
        let [g0, g1, gl, gr] = self.opwolf_gain;
        let voices = (i32::from(self.opwolf_adpcm[0].msm.output()) * g0
            + i32::from(self.opwolf_adpcm[1].msm.output()) * g1)
            >> 13;
        let mono = (((i32::from(l) + i32::from(r)) * route(0.35, YM2151)) >> 8) + voices;
        let out = |g: i32| half((mono * (g >> 2)) >> 10);
        (out(gl), out(gr))
    }

    /// The YM2610's way to the speakers: MAME's `taito_x.cpp`, `taito_h.cpp`, `ninjaw.cpp`,
    /// `warriorb.cpp` and `othunder.cpp`. *Ninja Warriors*' subwoofer, which plays the SSG, goes to
    /// both sides.
    fn opnb_gains(&self) -> OpnbGains {
        let ssg = route(0.75, YM2610_SSG);
        let p = self.opnb_pan.map(i32::from);
        match self.kind {
            BoardKind::TaitoH => OpnbGains { left: [256; 2], right: [256; 2], ssg: [ssg; 2] },
            BoardKind::Ninjaw | BoardKind::Warriorb => {
                let g = |v: i32| {
                    if self.kind == BoardKind::Ninjaw { v * 256 / 255 } else { v * 768 / 100 }
                };
                OpnbGains { left: [g(p[0]), g(p[2])], right: [g(p[1]), g(p[3])], ssg: [ssg; 2] }
            }
            BoardKind::Othunder => {
                let g = |v: i32| v * 256 / 31;
                OpnbGains {
                    left: [g(p[1]), g(p[3])],
                    right: [g(p[0]), g(p[2])],
                    ssg: [(p[1] + p[3]) * ssg / 62, (p[0] + p[2]) * ssg / 62],
                }
            }
            _ => OpnbGains { left: [256, 0], right: [0, 256], ssg: [ssg; 2] },
        }
    }

    fn catch_up_audio(&mut self, z80_at: u64) {
        if z80_at <= self.last_z80_cycle {
            return;
        }
        let dz = z80_at - self.last_z80_cycle;
        self.last_z80_cycle = z80_at;
        if !self.voice.rom.is_empty() {
            self.voice.run_counter(dz, self.render_audio);
        }

        let (synth_hz, cps): (u64, u64) = match self.sound_kind {
            SoundKind::Ym2610F2 => (8_000_000, 144),
            SoundKind::Ym2151F2 | SoundKind::Ym2151Early => (4_000_000, 64),
            SoundKind::Ym2203Volfied | SoundKind::DualYm2203Darius => {
                (4_000_000, u64::from(self.ym2203_a.prescaler.clocks_per_sample()))
            }
            SoundKind::DualYm2203Jumping => {
                (3_000_000, u64::from(self.ym2203_a.prescaler.clocks_per_sample()))
            }
        };
        let denom = self.z80_clock_hz * cps;
        let total = u128::from(self.synth_cycle_rem) + u128::from(dz) * u128::from(synth_hz);
        let samples = (total / u128::from(denom)) as u32;
        self.synth_cycle_rem = (total % u128::from(denom)) as u64;
        if samples == 0 {
            return;
        }

        if !self.render_audio {
            match self.sound_kind {
                SoundKind::Ym2610F2 => self.ym2610.step_timers_only(samples),
                SoundKind::Ym2151F2 | SoundKind::Ym2151Early => {
                    self.ym2151.step_timers_only(samples);
                    if !self.opwolf_adpcm_rom.is_empty() {
                        for _ in 0..samples {
                            self.step_opwolf_adpcm();
                        }
                    }
                }
                SoundKind::Ym2203Volfied => self.ym2203_a.step_timers_only(samples),
                SoundKind::DualYm2203Darius | SoundKind::DualYm2203Jumping => {
                    self.ym2203_a.step_timers_only(samples);
                    self.ym2203_b.step_timers_only(samples);
                }
            }
            return;
        }

        let opnb = self.opnb_gains();
        let darius = [self.darius.opn(0), self.darius.opn(1)];
        for _ in 0..samples {
            let (l, r) = match self.sound_kind {
                SoundKind::Ym2610F2 => {
                    let b_rom = if self.adpcm_b.is_empty() { &self.adpcm_a } else { &self.adpcm_b };
                    opnb.mix(&self.ym2610.step_sample_parts(&self.adpcm_a, b_rom, true, 36))
                }
                SoundKind::Ym2151F2 | SoundKind::Ym2151Early
                    if !self.opwolf_adpcm_rom.is_empty() =>
                {
                    let ym = self.ym2151.step_sample();
                    self.step_opwolf_adpcm();
                    self.opwolf_mix(ym)
                }
                // `twinhawk`: 0.45 a side.
                SoundKind::Ym2151F2 => {
                    let (l, r) = self.ym2151.step_sample();
                    let at = |s: i16| half((i32::from(s) * route(0.45, YM2151)) >> 8);
                    (at(l), at(r))
                }
                // One speaker, which takes both sides at 0.5.
                SoundKind::Ym2151Early => {
                    let (l, r) = self.ym2151.step_sample();
                    let s = half(((i32::from(l) + i32::from(r)) * route(0.50, YM2151)) >> 8);
                    (s, s)
                }
                SoundKind::Ym2203Volfied => {
                    let s = half(
                        self.ym2203_a
                            .step_sample_mixed(route(0.60, YM2203_FM), route(0.15, YM2203_SSG)),
                    );
                    (s, s)
                }
                SoundKind::DualYm2203Darius => {
                    let mut out = [0i32; 2];
                    for (ym, [fm_gain, ssg_gain]) in
                        [&mut self.ym2203_a, &mut self.ym2203_b].into_iter().zip(darius)
                    {
                        let (fm, ssg) = ym.step_sample_parts();
                        let fm = (i32::from(fm) * route(0.60, YM2203_FM)) >> 8;
                        let ssg = (i32::from(ssg) * route(0.08, YM2203_SSG)) >> 8;
                        for (o, (f, s)) in out.iter_mut().zip(fm_gain.into_iter().zip(ssg_gain)) {
                            *o += (fm * f + ssg * s) >> 8;
                        }
                    }
                    (half(out[0]), half(out[1]))
                }
                SoundKind::DualYm2203Jumping => {
                    let gains = (route(0.30, YM2203_FM), route(0.30, YM2203_SSG));
                    let s = half(
                        self.ym2203_a.step_sample_mixed(gains.0, gains.1)
                            + self.ym2203_b.step_sample_mixed(gains.0, gains.1),
                    );
                    (s, s)
                }
            };
            self.stereo_buf.push(l);
            self.stereo_buf.push(r);
        }
    }

    fn read_z80_rom(&self, addr: u16) -> u8 {
        if self.z80_rom.is_empty() {
            return 0xFF;
        }
        if self.sound_kind == SoundKind::Ym2203Volfied
            || self.sound_kind == SoundKind::DualYm2203Jumping
        {
            return self
                .z80_rom
                .get(usize::from(addr) % self.z80_rom.len())
                .copied()
                .unwrap_or(0xFF);
        }
        let idx = if addr < 0x4000 {
            usize::from(addr)
        } else {
            // Fixed 0x0000..0x3FFF + 16 KiB banked window at 0x4000..0x7FFF.
            // On Rainbow Islands (b22-14.43, 64 KiB), YM2151 CT1/CT2 bank 1..3 maps
            // directly to ROM offsets 0x4000, 0x8000, and 0xC000 (matching rbisland.cpp).
            let banks = (self.z80_rom.len() / 0x4000).max(1);
            (usize::from(self.z80_bank) % banks) * 0x4000 + usize::from(addr & 0x3FFF)
        };
        self.z80_rom.get(idx % self.z80_rom.len()).copied().unwrap_or(0xFF)
    }

    fn z80_irq(&self) -> bool {
        match self.sound_kind {
            SoundKind::Ym2610F2 => self.ym2610.irq(),
            SoundKind::Ym2151F2 | SoundKind::Ym2151Early => self.ym2151.irq(),
            SoundKind::Ym2203Volfied
            | SoundKind::DualYm2203Darius
            | SoundKind::DualYm2203Jumping => self.ym2203_a.irq(),
        }
    }
}

struct EarlyCpuABus<'a>(&'a mut Early68kState);

impl M68kBus for EarlyCpuABus<'_> {
    fn read_byte(&mut self, addr: u32, _at: u64) -> u8 {
        let w = self.0.read_cpua_word(addr & !1);
        if (addr & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
    }
    fn read_word(&mut self, addr: u32, _at: u64) -> u16 {
        self.0.read_cpua_word(addr)
    }
    fn write_byte(&mut self, addr: u32, val: u8, at: u64) {
        self.0.cpua_now = at;
        if (addr & 1) == 0 {
            self.0.write_cpua_word(addr & !1, u16::from(val) << 8, 0xFF00);
        } else {
            self.0.write_cpua_word(addr & !1, u16::from(val), 0x00FF);
        }
    }
    fn write_word(&mut self, addr: u32, val: u16, at: u64) {
        self.0.cpua_now = at;
        self.0.write_cpua_word(addr, val, 0xFFFF);
    }
    fn ipl(&mut self, at: u64) -> u8 {
        if at >= self.0.adc_due {
            self.0.adc_due = u64::MAX;
            self.0.adc_irq = true;
        }
        let mut lvl = if self.0.irq_vbl_a { self.0.vblank_irq } else { 0 };
        if self.0.adc_irq {
            lvl = lvl.max(6);
        }
        lvl
    }
    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.0.irq_vbl_a || self.0.adc_irq { at } else { self.0.adc_due }
    }
    fn acknowledge_interrupt(&mut self, level: u8, _at: u64) -> Option<u8> {
        // Operation Thunderbolt clears IRQs via 0x600000/0x600002; others use HOLD_LINE.
        if self.0.kind != BoardKind::Othunder {
            if level == 6 && self.0.adc_irq {
                self.0.adc_irq = false;
            } else if level == self.0.vblank_irq {
                self.0.irq_vbl_a = false;
            }
        }
        None
    }
}

struct EarlyCpuBBus<'a>(&'a mut Early68kState);

impl M68kBus for EarlyCpuBBus<'_> {
    fn read_byte(&mut self, addr: u32, _at: u64) -> u8 {
        let w = self.0.read_cpub_word(addr & !1);
        if (addr & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
    }
    fn read_word(&mut self, addr: u32, _at: u64) -> u16 {
        self.0.read_cpub_word(addr)
    }
    fn write_byte(&mut self, addr: u32, val: u8, _at: u64) {
        if (addr & 1) == 0 {
            self.0.write_cpub_word(addr & !1, u16::from(val) << 8, 0xFF00);
        } else {
            self.0.write_cpub_word(addr & !1, u16::from(val), 0x00FF);
        }
    }
    fn write_word(&mut self, addr: u32, val: u16, _at: u64) {
        self.0.write_cpub_word(addr, val, 0xFFFF);
    }
    fn ipl(&mut self, _at: u64) -> u8 {
        if self.0.irq_vbl_b { 4 } else { 0 }
    }
    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.0.irq_vbl_b { at } else { u64::MAX }
    }
    fn acknowledge_interrupt(&mut self, _level: u8, _at: u64) -> Option<u8> {
        self.0.irq_vbl_b = false;
        None
    }
}

struct EarlyZ80Bus<'a>(&'a mut Early68kState);

impl Z80Bus for EarlyZ80Bus<'_> {
    fn read(&mut self, address: u16, at: u64) -> u8 {
        if address < 0x8000 {
            return self.0.read_z80_rom(address);
        }
        match self.0.sound_kind {
            SoundKind::Ym2610F2 => match address {
                0xC000..=0xDFFF => self.0.z80_ram[usize::from(address - 0xC000)],
                0xE000..=0xE003 => {
                    self.0.catch_up_audio(at);
                    self.0.ym2610.read_port((address & 3) as u8)
                }
                0xE201 => {
                    let v = self.0.syt.slave_comm_r();
                    if !self.0.syt.nmi_asserted() {
                        self.0.syt_prev_nmi = false;
                    }
                    v
                }
                0xEA00 => {
                    if self.0.kind == BoardKind::Othunder {
                        0x07
                    } else {
                        0x00
                    }
                }
                _ => 0xFF,
            },
            SoundKind::Ym2151F2 => match address {
                0xC000..=0xDFFF => self.0.z80_ram[usize::from(address - 0xC000)],
                0xE000..=0xE001 => {
                    self.0.catch_up_audio(at);
                    self.0.ym2151.read_port((address & 1) as u8)
                }
                0xE201 => {
                    let v = self.0.syt.slave_comm_r();
                    if !self.0.syt.nmi_asserted() {
                        self.0.syt_prev_nmi = false;
                    }
                    v
                }
                0xEA00 => {
                    if self.0.kind == BoardKind::Othunder {
                        0x07
                    } else {
                        0x00
                    }
                }
                _ => 0xFF,
            },
            SoundKind::Ym2151Early => match address {
                0x8000..=0x8FFF => self.0.z80_ram[usize::from(address - 0x8000)],
                0x9000..=0x9001 => {
                    self.0.catch_up_audio(at);
                    self.0.ym2151.read_port((address & 1) as u8)
                }
                0xA001 => {
                    let v = self.0.syt.slave_comm_r();
                    if !self.0.syt.nmi_asserted() {
                        self.0.syt_prev_nmi = false;
                    }
                    v
                }
                _ => 0xFF,
            },
            SoundKind::Ym2203Volfied => match address {
                0x8000..=0x87FF => self.0.z80_ram[usize::from(address - 0x8000)],
                0x8801 => {
                    let v = self.0.syt.slave_comm_r();
                    if !self.0.syt.nmi_asserted() {
                        self.0.syt_prev_nmi = false;
                    }
                    v
                }
                0x9000..=0x9001 => {
                    self.0.catch_up_audio(at);
                    self.0.ym2203_a.read_port((address & 1) as u8)
                }
                _ => 0xFF,
            },
            SoundKind::DualYm2203Darius => match address {
                0x8000..=0x8FFF => self.0.z80_ram[usize::from(address - 0x8000)],
                0x9000..=0x9001 => {
                    self.0.catch_up_audio(at);
                    self.0.ym2203_a.read_port((address & 1) as u8)
                }
                0xA000..=0xA001 => {
                    self.0.catch_up_audio(at);
                    self.0.ym2203_b.read_port((address & 1) as u8)
                }
                0xB001 => {
                    let v = self.0.syt.slave_comm_r();
                    if !self.0.syt.nmi_asserted() {
                        self.0.syt_prev_nmi = false;
                    }
                    v
                }
                _ => 0xFF,
            },
            SoundKind::DualYm2203Jumping => match address {
                0x8000..=0x8FFF => self.0.z80_ram[usize::from(address - 0x8000)],
                0xB000..=0xB001 => {
                    self.0.catch_up_audio(at);
                    self.0.ym2203_a.read_port((address & 1) as u8)
                }
                0xB400..=0xB401 => {
                    self.0.catch_up_audio(at);
                    self.0.ym2203_b.read_port((address & 1) as u8)
                }
                0xB800 => self.0.sound_latch,
                0xC000..=0xFFFF => self.0.read_z80_rom(address),
                _ => 0xFF,
            },
        }
    }

    fn write(&mut self, address: u16, value: u8, at: u64) {
        match self.0.sound_kind {
            SoundKind::Ym2610F2 => match address {
                0xC000..=0xDFFF => self.0.z80_ram[usize::from(address - 0xC000)] = value,
                0xE000..=0xE003 => {
                    self.0.catch_up_audio(at);
                    self.0.ym2610.write_port((address & 3) as u8, value);
                }
                0xE200 => self.0.syt.slave_port_w(value),
                0xE201 => {
                    self.0.syt.slave_comm_w(value);
                    if !self.0.syt.nmi_asserted() {
                        self.0.syt_prev_nmi = false;
                    }
                }
                0xE400..=0xE403 => {
                    self.0.catch_up_audio(at);
                    let mask = if self.0.kind == BoardKind::Othunder { 0x1F } else { 0xFF };
                    self.0.opnb_pan[usize::from(address & 3)] = value & mask;
                }
                0xF200 => self.0.z80_bank = value & 0x0F,
                _ => {}
            },
            SoundKind::Ym2151F2 => match address {
                0xC000..=0xDFFF => self.0.z80_ram[usize::from(address - 0xC000)] = value,
                0xE000..=0xE001 => {
                    self.0.catch_up_audio(at);
                    self.0.ym2151.write_port((address & 1) as u8, value);
                }
                0xE200 => self.0.syt.slave_port_w(value),
                0xE201 => {
                    self.0.syt.slave_comm_w(value);
                    if !self.0.syt.nmi_asserted() {
                        self.0.syt_prev_nmi = false;
                    }
                }
                // `taitox_state::sound_bankswitch_w`; the YM2151 has no port wired here.
                0xF200 => self.0.z80_bank = value & 0x03,
                _ => {}
            },
            SoundKind::Ym2151Early => match address {
                0x8000..=0x8FFF => self.0.z80_ram[usize::from(address - 0x8000)] = value,
                0xB000..=0xB006 | 0xC000..=0xC006 if !self.0.opwolf_adpcm_rom.is_empty() => {
                    self.0.catch_up_audio(at);
                    let n = usize::from(address >= 0xC000);
                    self.0.opwolf_adpcm[n].write(usize::from(address & 7), value);
                    if address & 7 == 4 {
                        self.0.set_opwolf_vol(n, self.0.opwolf_adpcm[n].regs[5]);
                    }
                }
                0xB000 | 0xC000 | 0xD000 if !self.0.voice.rom.is_empty() => {
                    self.0.catch_up_audio(at);
                    let v = &mut self.0.voice;
                    match address {
                        0xB000 => v.pos = v.pos & 0x00FF | u16::from(value) << 8,
                        0xC000 => {
                            v.msm.set_reset(false);
                            v.low = false;
                        }
                        _ => {
                            v.msm.set_reset(true);
                            v.pos &= 0xFF00;
                        }
                    }
                }
                0xD000 | 0xE000 if !self.0.opwolf_adpcm_rom.is_empty() => {
                    self.0.catch_up_audio(at);
                    self.0.set_opwolf_vol(2 + usize::from(address == 0xE000), value);
                }
                0x9000..=0x9001 => {
                    self.0.catch_up_audio(at);
                    self.0.ym2151.write_port((address & 1) as u8, value);
                    if (address & 1) == 1 && self.0.ym2151.addr == 0x1B {
                        self.0.z80_bank = self.0.ym2151.ct & 0x03;
                    }
                }
                0xA000 => self.0.syt.slave_port_w(value),
                0xA001 => {
                    self.0.syt.slave_comm_w(value);
                    if !self.0.syt.nmi_asserted() {
                        self.0.syt_prev_nmi = false;
                    }
                }
                _ => {}
            },
            SoundKind::Ym2203Volfied => match address {
                0x8000..=0x87FF => self.0.z80_ram[usize::from(address - 0x8000)] = value,
                0x8800 => self.0.syt.slave_port_w(value),
                0x8801 => {
                    self.0.syt.slave_comm_w(value);
                    if !self.0.syt.nmi_asserted() {
                        self.0.syt_prev_nmi = false;
                    }
                }
                0x9000..=0x9001 => {
                    self.0.catch_up_audio(at);
                    self.0.ym2203_a.write_port((address & 1) as u8, value);
                }
                _ => {}
            },
            SoundKind::DualYm2203Darius => match address {
                0x8000..=0x8FFF => self.0.z80_ram[usize::from(address - 0x8000)] = value,
                0x9000..=0x9001 => {
                    self.0.catch_up_audio(at);
                    self.0.ym2203_a.write_port((address & 1) as u8, value);
                    self.0.darius.vol[0] = self.0.ym2203_a.port_a_out();
                    self.0.darius.vol[1] = self.0.ym2203_a.port_b_out();
                }
                0xA000..=0xA001 => {
                    self.0.catch_up_audio(at);
                    self.0.ym2203_b.write_port((address & 1) as u8, value);
                    self.0.darius.vol[2] = self.0.ym2203_b.port_a_out();
                    self.0.darius.vol[3] = self.0.ym2203_b.port_b_out();
                }
                0xB000 => self.0.syt.slave_port_w(value),
                0xB001 => {
                    self.0.syt.slave_comm_w(value);
                    if !self.0.syt.nmi_asserted() {
                        self.0.syt_prev_nmi = false;
                    }
                }
                0xC000 | 0xC400 | 0xC800 | 0xCC00 | 0xD000 => {
                    self.0.catch_up_audio(at);
                    self.0.darius.pan[usize::from((address - 0xC000) >> 10)] = value;
                }
                0xD400 => self.0.darius.command = value,
                0xDC00 => self.0.z80_bank = value & 0x03,
                _ => {}
            },
            SoundKind::DualYm2203Jumping => match address {
                0x8000..=0x8FFF => self.0.z80_ram[usize::from(address - 0x8000)] = value,
                0xB000..=0xB001 => {
                    self.0.catch_up_audio(at);
                    self.0.ym2203_a.write_port((address & 1) as u8, value);
                }
                0xB400..=0xB401 => {
                    self.0.catch_up_audio(at);
                    self.0.ym2203_b.write_port((address & 1) as u8, value);
                }
                _ => {}
            },
        }
    }

    fn input(&mut self, _port: u16, _at: u64) -> u8 {
        0xFF
    }
    fn output(&mut self, _port: u16, _value: u8, _at: u64) -> u32 {
        0
    }
    fn int(&mut self, at: u64) -> bool {
        self.0.catch_up_audio(at);
        self.0.z80_irq()
    }
    fn nmi(&mut self, _at: u64) -> bool {
        if self.0.sound_kind == SoundKind::DualYm2203Jumping {
            return false;
        }
        let cur = self.0.syt.nmi_asserted();
        let edge = cur && !self.0.syt_prev_nmi;
        self.0.syt_prev_nmi = cur;
        edge
    }
    fn next_nmi(&mut self, at: u64) -> u64 {
        if self.0.sound_kind == SoundKind::DualYm2203Jumping {
            return u64::MAX;
        }
        let cur = self.0.syt.nmi_asserted();
        if !cur {
            self.0.syt_prev_nmi = false;
            u64::MAX
        } else if !self.0.syt_prev_nmi {
            at
        } else {
            u64::MAX
        }
    }
    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.0.z80_irq() { at } else { (at / 64 + 1) * 64 }
    }
}

struct OpwolfbSubBus<'a>(&'a mut Early68kState);

impl Z80Bus for OpwolfbSubBus<'_> {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        match address {
            0x0000..=0x7FFF => self.0.sub_rom.get(usize::from(address)).copied().unwrap_or(0xFF),
            0x8800 => self.0.opwolf_in1(),
            0x9800 => self.0.opwolf_in0(),
            0xC000..=0xC7FF => self.0.shared_ram[usize::from(address - 0xC000)],
            _ => 0xFF,
        }
    }
    fn write(&mut self, address: u16, value: u8, _at: u64) {
        if (0xC000..=0xC7FF).contains(&address) {
            self.0.shared_ram[usize::from(address - 0xC000)] = value;
        }
    }
    fn input(&mut self, _port: u16, _at: u64) -> u8 {
        0xFF
    }
    fn output(&mut self, _port: u16, _value: u8, _at: u64) -> u32 {
        0
    }
    fn int(&mut self, _at: u64) -> bool {
        self.0.sub_z80_int
    }
    fn acknowledge(&mut self, _at: u64) -> u8 {
        self.0.sub_z80_int = false;
        0xFF
    }
}

/// *Darius*'s second Z80, which plays the samples: its ROM and four ports.
struct DariusSampleBus<'a>(&'a mut Early68kState);

impl Z80Bus for DariusSampleBus<'_> {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        self.0.adpcm_prog.get(usize::from(address)).copied().unwrap_or(0xFF)
    }
    fn write(&mut self, _address: u16, _value: u8, _at: u64) {}
    fn input(&mut self, port: u16, _at: u64) -> u8 {
        if port & 0xFF == 0 { self.0.darius.command } else { 0 }
    }
    fn output(&mut self, port: u16, value: u8, _at: u64) -> u32 {
        match port & 0xFF {
            0 => self.0.darius.nmi_on = false,
            1 => self.0.darius.nmi_on = true,
            2 => {
                self.0.voice.msm.write_data(value & 0x0F);
                self.0.voice.msm.set_reset(value & 0x20 == 0);
            }
            _ => {}
        }
        0
    }
    fn int(&mut self, _at: u64) -> bool {
        false
    }
    /// Every clock of the MSM5205, when the program lets it through.
    fn nmi(&mut self, at: u64) -> bool {
        let mut edge = false;
        if at > self.0.darius.next_vck + 16 * VOICE_CYCLES {
            self.0.darius.next_vck = at;
        }
        while at >= self.0.darius.next_vck {
            self.0.darius.next_vck += VOICE_CYCLES;
            let s = i32::from(self.0.voice.msm.step_vck());
            if self.0.render_audio {
                let [l, r] = self.0.darius.voice().map(|g| ((s * g) >> 8) as i16);
                self.0.voice.buf.extend([l, r]);
            }
            edge |= self.0.darius.nmi_on;
        }
        edge
    }
    fn next_nmi(&mut self, _at: u64) -> u64 {
        self.0.darius.next_vck
    }
}

/// Unified Taito early-68000 arcade board driver covering all 10 board families.
pub struct Early68kBoard {
    desc: &'static RomSetDesc,
    state: Early68kState,
    cpua: M68kCpu,
    cpub: M68kCpu,
    z80: Z80Cpu,
    sub_z80: Z80Cpu,
    indexed: Vec<u16>,
    pri_buf: Vec<u8>,
    fb: Framebuffer,
    mixer: AudioMixer,
    audio_sample_rem: u64,
    cpu_speed_percent: u32,
}

impl Early68kBoard {
    fn new(kind: BoardKind, rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let state = Early68kState::new(kind, rom_set, config)?;
        let w = state.screen_w;
        let h = state.screen_h;
        let mut board = Self {
            desc: rom_set.desc,
            state,
            cpua: M68kCpu::new(),
            cpub: M68kCpu::new(),
            z80: crate::z80::power_on(),
            sub_z80: crate::z80::power_on(),
            indexed: vec![0u16; w * h],
            pri_buf: vec![0u8; w * h],
            fb: Framebuffer::new(w as u32, h as u32),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            audio_sample_rem: 0,
            cpu_speed_percent: config.cpu_speed_percent.clamp(25, 400),
        };
        board.reset();
        Ok(board)
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_16x16_tile(
        gfx: &[u8],
        count: usize,
        dest: &mut [u16],
        pri_buf: &mut [u8],
        w: usize,
        h: usize,
        code: usize,
        color: u16,
        flipx: bool,
        flipy: bool,
        x: i32,
        y: i32,
        pri_mask: u8,
        opaque: bool,
    ) {
        if count == 0 {
            return;
        }
        let base = (code % count) * 256;
        for py in 0..16i32 {
            let sy = y + py;
            if sy < 0 || sy >= h as i32 {
                continue;
            }
            let src_y = if flipy { 15 - py } else { py } as usize;
            let dst_row = (sy as usize) * w;
            for px in 0..16i32 {
                let sx = x + px;
                if sx < 0 || sx >= w as i32 {
                    continue;
                }
                let src_x = if flipx { 15 - px } else { px } as usize;
                let pen = gfx[base + src_y * 16 + src_x];
                if pen != 0 || opaque {
                    let idx = dst_row + (sx as usize);
                    if (pri_buf[idx] & pri_mask) == 0 {
                        dest[idx] = ((color << 4) | u16::from(pen)) & 0x0FFF;
                    }
                }
            }
        }
    }

    fn render_taito_x(&mut self) {
        let w = self.state.screen_w;
        let h = self.state.screen_h;
        let vis_y = self.state.vis_y;
        self.indexed.fill(0x1F0);
        self.pri_buf.fill(0);

        let ctrl = self.state.x1_ctrl[0];
        let ctrl2 = self.state.x1_ctrl[1];
        let flip = (ctrl & 0x40) != 0;
        let bank = if ((ctrl2 ^ (!ctrl2 << 1)) & 0x40) != 0 { 0x1000usize } else { 0 };
        let mut numcol = usize::from(ctrl2 & 0x0F);
        if numcol == 1 {
            numcol = 16;
        }
        let mut startcol = 0usize;
        if (ctrl & 0x01) != 0 {
            startcol += 4;
        }
        if (ctrl & 0x02) != 0 {
            startcol += 8;
        }
        let upper = u32::from(self.state.x1_ctrl[2]) | (u32::from(self.state.x1_ctrl[3]) << 8);

        // Background columns (with 512x256 wrap matching X1-001).
        // MAME set_bg_yoffsets(flip = +1, noflip = -1).
        let bg_yoffs: i32 = if flip { 1 } else { -1 };
        for col in 0..numcol {
            let sx_scroll = i32::from(self.state.x1_ylow[0x200 + col * 16 + 4]);
            let sy_scroll = i32::from(self.state.x1_ylow[0x200 + col * 16]);
            for offs in 0..32usize {
                let i = ((col + startcol) & 0x0F) * 32 + offs;
                let code_w = self.state.x1_code[(i + 0x400 + bank) & 0x1FFF];
                let col_w = self.state.x1_code[(i + 0x600 + bank) & 0x1FFF];
                let code = usize::from(code_w & 0x3FFF);
                let mut flipx = (code_w & 0x8000) != 0;
                let mut flipy = (code_w & 0x4000) != 0;
                let color = (col_w >> 11) & 0x1F;
                let mut sx = sx_scroll + ((offs & 1) as i32) * 16;
                if (upper & (1 << col)) != 0 {
                    sx -= 256;
                }
                let mut sy = -(sy_scroll + bg_yoffs) + ((offs / 2) as i32) * 16;
                if flip {
                    sy = 0xF0 - sy;
                    flipx = !flipx;
                    flipy = !flipy;
                }
                let dx = sx & 0x1FF;
                let dy = (sy & 0xFF) - vis_y;
                for &ox in &[dx, dx - 512] {
                    if ox <= -16 || ox >= w as i32 {
                        continue;
                    }
                    for &oy in &[dy, dy - 256] {
                        if oy <= -16 || oy >= h as i32 {
                            continue;
                        }
                        Self::draw_16x16_tile(
                            &self.state.gfx_sprites,
                            self.state.sprite_count,
                            &mut self.indexed,
                            &mut self.pri_buf,
                            w,
                            h,
                            code,
                            color,
                            flipx,
                            flipy,
                            ox,
                            oy,
                            0,
                            false,
                        );
                    }
                }
            }
        }

        // Foreground sprites (512 entries, back-to-front).
        // MAME set_fg_yoffsets(flip, noflip): (-0x12, 0x0e) for superman/twinhawk, (-0x0a, 0x0e) for others.
        let fg_flip_yoffs: i32 = if self.state.shortname.starts_with("superman")
            || self.state.shortname.starts_with("twinhawk")
            || self.state.shortname.starts_with("daisenpu")
        {
            -0x12
        } else {
            -0x0A
        };
        let fg_yoffs: i32 = if flip { fg_flip_yoffs } else { 0x0E };
        let screen_total_h: i32 = 256;
        let vis_max_y_plus_1: i32 = vis_y + h as i32;
        for i in (0..512usize).rev() {
            let code_w = self.state.x1_code[(bank + i) & 0x1FFF];
            let x_w = self.state.x1_code[(bank + 0x200 + i) & 0x1FFF];
            let code = usize::from(code_w & 0x3FFF);
            let color = (x_w >> 11) & 0x1F;
            let mut flipx = (code_w & 0x8000) != 0;
            let mut flipy = (code_w & 0x4000) != 0;
            let sx = i32::from(x_w & 0xFF) - i32::from(x_w & 0x100);
            let mut sy = i32::from(self.state.x1_ylow[i]);
            if flip {
                sy = screen_total_h - sy + (screen_total_h - vis_max_y_plus_1);
                flipx = !flipx;
                flipy = !flipy;
            }
            let sy_raw = (sy + fg_yoffs) & 0xFF;
            let dy = screen_total_h - sy_raw - vis_y;
            let dx = sx & 0x1FF;
            for &ox in &[dx, dx - 512] {
                if ox <= -16 || ox >= w as i32 {
                    continue;
                }
                for &oy in &[dy, dy - 256] {
                    if oy <= -16 || oy >= h as i32 {
                        continue;
                    }
                    Self::draw_16x16_tile(
                        &self.state.gfx_sprites,
                        self.state.sprite_count,
                        &mut self.indexed,
                        &mut self.pri_buf,
                        w,
                        h,
                        code,
                        color,
                        flipx,
                        flipy,
                        ox,
                        oy,
                        0,
                        false,
                    );
                }
            }
        }

        blit_indexed_to_fb(&self.indexed, &self.state.pal[0], &mut self.fb);
    }

    fn render_othunder_sprites(&mut self) {
        let w = self.state.screen_w;
        let h = self.state.screen_h;
        let vis_y = self.state.vis_y;
        let primasks = [0x04u8, 0x06u8];

        for offs in (0..0x300).step_by(4).rev() {
            let d0 = self.state.spriteram[offs];
            let zoomy = i32::from((d0 & 0xFE00) >> 9) + 1;
            let mut y = i32::from(d0 & 0x01FF) + 3;
            let d1 = self.state.spriteram[offs + 1];
            let pri = usize::from((d1 >> 15) & 1);
            let flipx = (d1 & 0x4000) != 0;
            let mut x = i32::from(d1 & 0x01FF);
            let d2 = self.state.spriteram[offs + 2];
            let color = (d2 >> 8) & 0xFF;
            let zoomx = i32::from(d2 & 0x007F) + 1;
            let d3 = self.state.spriteram[offs + 3];
            let flipy = (d3 & 0x8000) != 0;
            let tilenum = usize::from(d3 & 0x1FFF);
            if tilenum == 0 {
                continue;
            }
            if x > 0x140 {
                x -= 0x200;
            }
            if y > 0x140 {
                y -= 0x200;
            }
            let map_off = tilenum << 5;
            for j in 0..8i32 {
                for k in 0..4i32 {
                    let px = if flipx { 3 - k } else { k } as usize;
                    let py = if flipy { 7 - j } else { j } as usize;
                    let code = self
                        .state
                        .spritemap
                        .get(map_off + px + (py << 2))
                        .copied()
                        .unwrap_or(0xFFFF);
                    if code == 0xFFFF {
                        continue;
                    }
                    let curx = x + (k * zoomx) / 4;
                    let cury = y + (j * zoomy) / 8;
                    let zx = x + ((k + 1) * zoomx) / 4 - curx;
                    let zy = y + ((j + 1) * zoomy) / 8 - cury;
                    if zx <= 0 || zy <= 0 {
                        continue;
                    }
                    let base = (usize::from(code) % self.state.sprite_count) * 16 * 8;
                    let step_x = (16 << 16) / zx;
                    let step_y = (8 << 16) / zy;
                    let mut sy_fp = if flipy { (zy - 1) * step_y } else { 0 };
                    let dy_fp = if flipy { -step_y } else { step_y };
                    for py_i in 0..zy {
                        let sy = cury + py_i - vis_y;
                        if (0..h as i32).contains(&sy) {
                            let src_y = ((sy_fp >> 16) as usize).min(7);
                            let dst_row = (sy as usize) * w;
                            let mut sx_fp = if flipx { (zx - 1) * step_x } else { 0 };
                            let dx_fp = if flipx { -step_x } else { step_x };
                            for px_i in 0..zx {
                                let sx = curx + px_i;
                                if (0..w as i32).contains(&sx) {
                                    let src_x = ((sx_fp >> 16) as usize).min(15);
                                    let pen = self.state.gfx_sprites[base + src_y * 16 + src_x];
                                    if pen != 0 {
                                        let idx = dst_row + (sx as usize);
                                        if (self.pri_buf[idx] & primasks[pri]) == 0 {
                                            self.indexed[idx] =
                                                ((color << 4) | u16::from(pen)) & 0x0FFF;
                                        }
                                    }
                                }
                                sx_fp += dx_fp;
                            }
                        }
                        sy_fp += dy_fp;
                    }
                }
            }
        }
    }

    fn render_video(&mut self) {
        let w = self.state.screen_w;
        let h = self.state.screen_h;
        let vis_x = self.state.vis_x;
        let vis_y = self.state.vis_y;

        match self.state.kind {
            BoardKind::Rastan => {
                self.indexed.fill(0);
                self.pri_buf.fill(0);
                if let Some(ref p) = self.state.pc080 {
                    p.draw_layer(
                        &mut self.indexed,
                        &mut self.pri_buf,
                        w,
                        h,
                        0,
                        vis_y,
                        0,
                        true,
                        1,
                        0,
                    );
                    p.draw_layer(
                        &mut self.indexed,
                        &mut self.pri_buf,
                        w,
                        h,
                        0,
                        vis_y,
                        1,
                        false,
                        2,
                        0xFF,
                    );
                }
                if let Some(ref oj) = self.state.pc090 {
                    let colbank = (oj.sprite_ctrl & 0xE0) >> 1;
                    let pmask = if (oj.sprite_ctrl & 0x10) != 0 { 0x02 } else { 0x00 };
                    oj.draw_sprites(
                        &mut self.indexed,
                        &mut self.pri_buf,
                        w,
                        h,
                        0,
                        vis_y,
                        colbank,
                        pmask,
                    );
                }
                blit_indexed_to_fb(&self.indexed, &self.state.pal[0], &mut self.fb);
            }
            BoardKind::TaitoX => self.render_taito_x(),
            BoardKind::TaitoH => {
                self.indexed.fill(0);
                self.pri_buf.fill(0);
                if let Some(ref vco) = self.state.vco {
                    if self.state.is_syvalion {
                        vco.draw_tilemap(
                            &mut self.indexed,
                            &mut self.pri_buf,
                            w,
                            h,
                            vis_x,
                            vis_y,
                            0,
                            true,
                            0,
                            0,
                        );
                        vco.draw_tilemap(
                            &mut self.indexed,
                            &mut self.pri_buf,
                            w,
                            h,
                            vis_x,
                            vis_y,
                            1,
                            false,
                            0,
                            0,
                        );
                        vco.draw_sprites(
                            &mut self.indexed,
                            w,
                            h,
                            vis_x,
                            vis_y,
                            false,
                            Tc0080SpritePriority::All,
                        );
                        vco.draw_tilemap(
                            &mut self.indexed,
                            &mut self.pri_buf,
                            w,
                            h,
                            vis_x,
                            vis_y,
                            2,
                            false,
                            0,
                            0,
                        );
                    } else {
                        let (zoomy_en, pri0, pri1) = if self.state.is_dleague {
                            (
                                false,
                                Tc0080SpritePriority::Dleague(0),
                                Tc0080SpritePriority::Dleague(1),
                            )
                        } else {
                            (
                                true,
                                Tc0080SpritePriority::Recordbr(0),
                                Tc0080SpritePriority::Recordbr(1),
                            )
                        };
                        vco.draw_tilemap(
                            &mut self.indexed,
                            &mut self.pri_buf,
                            w,
                            h,
                            vis_x,
                            vis_y,
                            0,
                            true,
                            0,
                            0,
                        );
                        vco.draw_sprites(&mut self.indexed, w, h, vis_x, vis_y, zoomy_en, pri0);
                        vco.draw_tilemap(
                            &mut self.indexed,
                            &mut self.pri_buf,
                            w,
                            h,
                            vis_x,
                            vis_y,
                            1,
                            false,
                            0,
                            0,
                        );
                        vco.draw_sprites(&mut self.indexed, w, h, vis_x, vis_y, zoomy_en, pri1);
                        vco.draw_tilemap(
                            &mut self.indexed,
                            &mut self.pri_buf,
                            w,
                            h,
                            vis_x,
                            vis_y,
                            2,
                            false,
                            0,
                            0,
                        );
                    }
                }
                blit_indexed_to_fb(&self.indexed, &self.state.pal[0], &mut self.fb);
            }
            BoardKind::Rbisland => {
                self.indexed.fill(0);
                self.pri_buf.fill(0);
                if let Some(ref p) = self.state.pc080 {
                    p.draw_layer(
                        &mut self.indexed,
                        &mut self.pri_buf,
                        w,
                        h,
                        0,
                        vis_y,
                        0,
                        true,
                        1,
                        0,
                    );
                    if !self.state.is_jumping {
                        p.draw_layer(
                            &mut self.indexed,
                            &mut self.pri_buf,
                            w,
                            h,
                            0,
                            vis_y,
                            1,
                            false,
                            2,
                            0xFF,
                        );
                    }
                }
                if self.state.is_jumping {
                    let colbank = (self.state.sprite_ctrl & 0xE0) >> 1;
                    for offs in (0..0x400).step_by(8).rev() {
                        let code = usize::from(self.state.spriteram[offs]);
                        if code == 0 {
                            continue;
                        }
                        let color = (self.state.spriteram[offs + 1] & 0x0F) | colbank;
                        let attr = self.state.spriteram[offs + 2];
                        let flipx = (attr & 1) != 0;
                        let flipy = (attr & 2) != 0;
                        let x = i32::from(self.state.spriteram[offs + 3] & 0x1FF) - 16;
                        let y = 240 - i32::from(self.state.spriteram[offs + 4] & 0x1FF) - vis_y;
                        Self::draw_16x16_tile(
                            &self.state.gfx_sprites,
                            self.state.sprite_count,
                            &mut self.indexed,
                            &mut self.pri_buf,
                            w,
                            h,
                            code,
                            color,
                            flipx,
                            flipy,
                            x,
                            y,
                            0,
                            false,
                        );
                    }
                    if let Some(ref p) = self.state.pc080 {
                        p.draw_layer(
                            &mut self.indexed,
                            &mut self.pri_buf,
                            w,
                            h,
                            0,
                            vis_y,
                            1,
                            false,
                            2,
                            0xFF,
                        );
                    }
                } else if let Some(ref oj) = self.state.pc090 {
                    let colbank = (oj.sprite_ctrl & 0xE0) >> 1;
                    oj.draw_sprites(
                        &mut self.indexed,
                        &mut self.pri_buf,
                        w,
                        h,
                        0,
                        vis_y,
                        colbank,
                        0,
                    );
                }
                blit_indexed_to_fb(&self.indexed, &self.state.pal[0], &mut self.fb);
            }
            BoardKind::Opwolf => {
                self.indexed.fill(0);
                self.pri_buf.fill(0);
                if let Some(ref p) = self.state.pc080 {
                    p.draw_layer(
                        &mut self.indexed,
                        &mut self.pri_buf,
                        w,
                        h,
                        0,
                        vis_y,
                        0,
                        true,
                        1,
                        0,
                    );
                    p.draw_layer(
                        &mut self.indexed,
                        &mut self.pri_buf,
                        w,
                        h,
                        0,
                        vis_y,
                        1,
                        false,
                        2,
                        0xFF,
                    );
                }
                if let Some(ref oj) = self.state.pc090 {
                    let colbank = (oj.sprite_ctrl & 0xE0) >> 1;
                    // Sprites sit under the opaque pixels of layer 1, which holds the
                    // sidebar: priority is hardwired by the PAL at IC19 (MAME `opwolf.cpp`
                    // `colpri_cb`, `pri_mask = 0xfc`).
                    oj.draw_sprites(
                        &mut self.indexed,
                        &mut self.pri_buf,
                        w,
                        h,
                        0,
                        vis_y,
                        colbank,
                        0x02,
                    );
                }
                let dst = self.fb.rgba_mut();
                for (i, &pen) in self.indexed.iter().enumerate() {
                    let raw = self.state.pal[0].ram[usize::from(pen & 0x0FFF)];
                    let c = decode_opwolf_color(raw);
                    let off = i * 4;
                    dst[off] = c[0];
                    dst[off + 1] = c[1];
                    dst[off + 2] = c[2];
                    dst[off + 3] = 0xFF;
                }
            }
            BoardKind::Othunder => {
                self.indexed.fill(0);
                self.pri_buf.fill(0);
                let l0 = self.state.scn[0].bottom_layer();
                let l1 = l0 ^ 1;
                self.state.scn[0].draw_layer(
                    &mut self.indexed,
                    &mut self.pri_buf,
                    w,
                    h,
                    0,
                    vis_y,
                    l0,
                    true,
                    1,
                    0,
                );
                self.state.scn[0].draw_layer(
                    &mut self.indexed,
                    &mut self.pri_buf,
                    w,
                    h,
                    0,
                    vis_y,
                    l1,
                    false,
                    2,
                    0xFF,
                );
                self.state.scn[0].draw_layer(
                    &mut self.indexed,
                    &mut self.pri_buf,
                    w,
                    h,
                    0,
                    vis_y,
                    2,
                    false,
                    4,
                    0xFF,
                );
                self.render_othunder_sprites();
                // Operation Thunderbolt uses a cabinet mirror (ORIENTATION_FLIP_X).
                let dst = self.fb.rgba_mut();
                for sy in 0..h {
                    let row = sy * w;
                    for sx in 0..w {
                        let c =
                            self.state.pal[0].color(usize::from(self.indexed[row + (w - 1 - sx)]));
                        let off = (row + sx) * 4;
                        dst[off] = c[0];
                        dst[off + 1] = c[1];
                        dst[off + 2] = c[2];
                        dst[off + 3] = 0xFF;
                    }
                }
            }
            BoardKind::Volfied => {
                self.indexed.fill(0);
                self.pri_buf.fill(0);
                let page_base = if (self.state.volfied_ctrl & 1) != 0 { 0x2_0000usize } else { 0 };
                for sy in 0..h {
                    let raw_y = (vis_y as usize) + sy;
                    let src_row = page_base + raw_y * 512;
                    let dst_row = sy * w;
                    for sx in 0..w {
                        let px = self.state.volfied_vram[src_row + sx + 1];
                        let mut color = (px << 2) & 0x0700;
                        if (px & 0x8000) != 0 {
                            color |= 0x0800 | ((px >> 9) & 0x000F);
                            if (px & 0x2000) != 0 {
                                color &= !0x000F;
                            }
                        } else {
                            color |= px & 0x000F;
                        }
                        self.indexed[dst_row + sx] = color;
                    }
                }
                if let Some(ref oj) = self.state.pc090 {
                    // Volfied uses 13-bit palette indices (0x1000..0x1FFF for sprites).
                    let colbank = 0x100 | ((oj.sprite_ctrl & 0x3C) << 2);
                    for s in 0..256 {
                        let offs = s * 4;
                        let data = oj.ram_buffered[offs];
                        let mut flipy = (data & 0x8000) != 0;
                        let mut flipx = (data & 0x4000) != 0;
                        let color = (data & 0x000F) | colbank;
                        let code = usize::from(oj.ram_buffered[offs + 2] & 0x1FFF);
                        if code == 0 {
                            continue;
                        }
                        let code = code % oj.tile_count;
                        let mut x = i32::from(oj.ram_buffered[offs + 3] & 0x01FF);
                        let mut y = i32::from(oj.ram_buffered[offs + 1] & 0x01FF);
                        if x > 0x140 {
                            x -= 0x200;
                        }
                        if y > 0x140 {
                            y -= 0x200;
                        }
                        if (oj.ctrl & 1) == 0 {
                            x = 320 - x - 16;
                            y = 256 - y - 16;
                            flipx = !flipx;
                            flipy = !flipy;
                        }
                        y -= vis_y;
                        for py in 0..16i32 {
                            let sy = y + py;
                            if sy < 0 || sy >= h as i32 {
                                continue;
                            }
                            let src_y = if flipy { 15 - py } else { py } as usize;
                            let dst_row = (sy as usize) * w;
                            for px in 0..16i32 {
                                let sx = x + px;
                                if sx < 0 || sx >= w as i32 {
                                    continue;
                                }
                                let src_x = if flipx { 15 - px } else { px } as usize;
                                let pen = oj.gfx[code * 256 + src_y * 16 + src_x];
                                if pen != 0 {
                                    let idx = dst_row + (sx as usize);
                                    if (self.pri_buf[idx] & 0x80) == 0 {
                                        self.indexed[idx] =
                                            ((color << 4) | u16::from(pen)) & 0x1FFF;
                                        self.pri_buf[idx] |= 0x80;
                                    }
                                }
                            }
                        }
                    }
                }
                let dst = self.fb.rgba_mut();
                for (i, &pen) in self.indexed.iter().enumerate() {
                    let raw = self.state.volfied_pal[usize::from(pen & 0x1FFF)];
                    let c = decode_taito_color(raw, PaletteFormat::Xbgr555);
                    let off = i * 4;
                    dst[off] = c[0];
                    dst[off + 1] = c[1];
                    dst[off + 2] = c[2];
                    dst[off + 3] = 0xFF;
                }
            }
            BoardKind::Darius => {
                self.indexed.fill(0);
                self.pri_buf.fill(0);
                if let Some(ref p) = self.state.pc080 {
                    p.draw_layer(
                        &mut self.indexed,
                        &mut self.pri_buf,
                        w,
                        h,
                        0,
                        vis_y,
                        0,
                        true,
                        1,
                        0,
                    );
                    p.draw_layer(
                        &mut self.indexed,
                        &mut self.pri_buf,
                        w,
                        h,
                        0,
                        vis_y,
                        1,
                        false,
                        2,
                        0xFF,
                    );
                }
                // Darius sprites across the 864x224 triple-screen span.
                for offs in (0..0x780).step_by(4) {
                    let code = usize::from(self.state.spriteram[offs + 2] & 0x1FFF);
                    if code == 0 {
                        continue;
                    }
                    let mut sy =
                        i32::from((256u16.wrapping_sub(self.state.spriteram[offs])) & 0x1FF)
                            - 8
                            - vis_y;
                    let mut sx = i32::from(self.state.spriteram[offs + 1] & 0x3FF);
                    let flipx = (self.state.spriteram[offs + 2] & 0x4000) != 0;
                    let flipy = (self.state.spriteram[offs + 2] & 0x8000) != 0;
                    let d3 = self.state.spriteram[offs + 3];
                    let pri = (d3 & 0x80) != 0;
                    let color = d3 & 0x7F;
                    if sx > 900 {
                        sx -= 1024;
                    }
                    if sy > 400 {
                        sy -= 512;
                    }
                    Self::draw_16x16_tile(
                        &self.state.gfx_sprites,
                        self.state.sprite_count,
                        &mut self.indexed,
                        &mut self.pri_buf,
                        w,
                        h,
                        code,
                        color,
                        flipx,
                        flipy,
                        sx,
                        sy,
                        if pri { 0 } else { 2 },
                        false,
                    );
                }
                // Darius 128x64 2bpp FG text layer (`fg_ram`).
                for sy in 0..h {
                    let ty = ((sy as i32 + vis_y - 8) & 0x1FF) as usize;
                    let row = ty >> 3;
                    let fy = ty & 7;
                    let dst_row = sy * w;
                    for sx in 0..w {
                        let col = (sx >> 3) & 0x7F;
                        let fx = sx & 7;
                        let tidx = row * 128 + col;
                        let attr = self.state.fg_ram[tidx];
                        let code = usize::from(self.state.fg_ram[tidx + 0x2000] & 0x7FF)
                            % self.state.text_count;
                        let flipx = (attr & 0x4000) != 0;
                        let flipy = (attr & 0x8000) != 0;
                        let px = if flipx { 7 - fx } else { fx };
                        let py = if flipy { 7 - fy } else { fy };
                        let pen = self.state.gfx_text[code * 64 + py * 8 + px];
                        if pen != 0 {
                            let color = attr & 0x7F;
                            self.indexed[dst_row + sx] = ((color << 4) | u16::from(pen)) & 0x0FFF;
                        }
                    }
                }
                blit_indexed_to_fb(&self.indexed, &self.state.pal[0], &mut self.fb);
            }
            BoardKind::Ninjaw => {
                // 3 screens x 288x224 = 864x224, each with its own TC0100SCN and TC0110PCR.
                let sw = 288usize;
                let mut scr_idx = vec![0u16; sw * h];
                let mut scr_pri = vec![0u8; sw * h];
                let dst = self.fb.rgba_mut();
                for chip in 0..3usize {
                    scr_idx.fill(0);
                    scr_pri.fill(0);
                    let l0 = self.state.scn[chip].bottom_layer();
                    let l1 = l0 ^ 1;
                    self.state.scn[chip].draw_layer(
                        &mut scr_idx,
                        &mut scr_pri,
                        sw,
                        h,
                        0,
                        vis_y,
                        l0,
                        true,
                        1,
                        0,
                    );
                    self.state.scn[chip].draw_layer(
                        &mut scr_idx,
                        &mut scr_pri,
                        sw,
                        h,
                        0,
                        vis_y,
                        l1,
                        false,
                        2,
                        0xFF,
                    );
                    self.state.scn[chip].draw_layer(
                        &mut scr_idx,
                        &mut scr_pri,
                        sw,
                        h,
                        0,
                        vis_y,
                        2,
                        false,
                        4,
                        0xFF,
                    );
                    let x_offs = (chip * sw) as i32;
                    for offs in (0..0x2000).step_by(4) {
                        let code = usize::from(self.state.spriteram[offs + 2] & 0x7FFF);
                        if code == 0 {
                            continue;
                        }
                        let mut x =
                            i32::from((self.state.spriteram[offs].wrapping_sub(32)) & 0x3FF)
                                - x_offs;
                        let mut y = i32::from(self.state.spriteram[offs + 1] & 0x1FF) - vis_y;
                        let d3 = self.state.spriteram[offs + 3];
                        let flipx = (d3 & 1) != 0;
                        let flipy = (d3 & 2) != 0;
                        let pri = (d3 & 4) != 0;
                        let color = (d3 & 0x7F00) >> 8;
                        if x > 0x3C0 {
                            x -= 0x400;
                        }
                        if y > 0x180 {
                            y -= 0x200;
                        }
                        Self::draw_16x16_tile(
                            &self.state.gfx_sprites,
                            self.state.sprite_count,
                            &mut scr_idx,
                            &mut scr_pri,
                            sw,
                            h,
                            code,
                            color,
                            flipx,
                            flipy,
                            x,
                            y,
                            if pri { 6 } else { 4 },
                            false,
                        );
                    }
                    for sy in 0..h {
                        for sx in 0..sw {
                            let c = self.state.pal[chip].color(usize::from(scr_idx[sy * sw + sx]));
                            let off = (sy * w + chip * sw + sx) * 4;
                            dst[off] = c[0];
                            dst[off + 1] = c[1];
                            dst[off + 2] = c[2];
                            dst[off + 3] = 0xFF;
                        }
                    }
                }
            }
            BoardKind::Warriorb => {
                // 2 screens x 320xH = 640xH, each with its own TC0100SCN and TC0110PCR.
                let sw = 320usize;
                let mut scr_idx = vec![0u16; sw * h];
                let mut scr_pri = vec![0u8; sw * h];
                let dst = self.fb.rgba_mut();
                for chip in 0..2usize {
                    scr_idx.fill(0);
                    scr_pri.fill(0);
                    let l0 = self.state.scn[chip].bottom_layer();
                    let l1 = l0 ^ 1;
                    self.state.scn[chip].draw_layer(
                        &mut scr_idx,
                        &mut scr_pri,
                        sw,
                        h,
                        0,
                        vis_y,
                        l0,
                        true,
                        1,
                        0,
                    );
                    self.state.scn[chip].draw_layer(
                        &mut scr_idx,
                        &mut scr_pri,
                        sw,
                        h,
                        0,
                        vis_y,
                        l1,
                        false,
                        2,
                        0xFF,
                    );
                    self.state.scn[chip].draw_layer(
                        &mut scr_idx,
                        &mut scr_pri,
                        sw,
                        h,
                        0,
                        vis_y,
                        2,
                        false,
                        4,
                        0xFF,
                    );
                    let x_offs = (chip * sw) as i32;
                    for offs in (0..0xA00).step_by(4) {
                        let code = usize::from(self.state.spriteram[offs + 1] & 0x7FFF);
                        if code == 0 {
                            continue;
                        }
                        let d0 = self.state.spriteram[offs];
                        let mut y = (-(i32::from(d0 & 0x1FF)) - 24) & 0x1FF;
                        let flipy = (d0 & 0x200) != 0;
                        let d2 = self.state.spriteram[offs + 2];
                        let pri = (d2 & 0x100) != 0;
                        let color = d2 & 0x7F;
                        let d3 = self.state.spriteram[offs + 3];
                        let mut x = i32::from(d3 & 0x3FF) - x_offs;
                        let flipx = (d3 & 0x400) != 0;
                        if x > 0x3C0 {
                            x -= 0x400;
                        }
                        if y > 0x180 {
                            y -= 0x200;
                        }
                        Self::draw_16x16_tile(
                            &self.state.gfx_sprites,
                            self.state.sprite_count,
                            &mut scr_idx,
                            &mut scr_pri,
                            sw,
                            h,
                            code,
                            color,
                            flipx,
                            flipy,
                            x,
                            y - vis_y,
                            if pri { 6 } else { 0 },
                            false,
                        );
                    }
                    for sy in 0..h {
                        for sx in 0..sw {
                            let c = self.state.pal[chip].color(usize::from(scr_idx[sy * sw + sx]));
                            let off = (sy * w + chip * sw + sx) * 4;
                            dst[off] = c[0];
                            dst[off + 1] = c[1];
                            dst[off + 2] = c[2];
                            dst[off + 3] = 0xFF;
                        }
                    }
                }
            }
        }
    }
}

impl ArcadeDriver for Early68kBoard {
    /// Darius and The Ninja Warriors have three monitors side by side, Warrior Blade two.
    fn monitors(&self) -> (u32, u32) {
        match self.rom_set().screen.width {
            864 => (3, 1),
            640 => (2, 1),
            _ => (1, 1),
        }
    }

    fn light_guns(&self) -> usize {
        match self.state.kind {
            BoardKind::Opwolf => 1,
            BoardKind::Othunder => 2,
            _ => 0,
        }
    }

    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        let label = match self.state.kind {
            BoardKind::Rastan => "Taito Rastan (68000 + PC080SN + PC090OJ + YM2151)",
            BoardKind::TaitoX => "Taito X-System (68000 + SETA X1-001 + YM2610/YM2151)",
            BoardKind::TaitoH => "Taito H-System (68000 + TC0080VCO + YM2610)",
            BoardKind::Rbisland => "Taito Rainbow Islands (68000 + PC080SN + PC090OJ + C-Chip HLE)",
            BoardKind::Opwolf => "Taito Operation Wolf (68000 + PC080SN + PC090OJ + C-Chip HLE)",
            BoardKind::Othunder => "Taito Operation Thunderbolt (68000 + TC0100SCN + YM2610)",
            BoardKind::Volfied => "Taito Volfied (68000 + Bitmap VRAM + PC090OJ + C-Chip HLE)",
            BoardKind::Darius => "Taito Darius (Dual 68000 + 3-Screen PC080SN + Dual YM2203)",
            BoardKind::Ninjaw => "Taito Ninja Warriors / Darius II (Dual 68000 + 3x TC0100SCN)",
            BoardKind::Warriorb => "Taito Warrior Blade / Sagaia (68000 16 MHz + 2x TC0100SCN)",
        };
        format!("{label} [{}]", self.state.shortname)
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.state.input = *input;
        self.state.render_audio = render_audio;
        self.state.stereo_buf.clear();
        self.state.voice.buf.clear();

        self.state.sync_ym2203_ports();
        if self.state.is_syvalion {
            self.state.track_x = self.state.track_x.wrapping_add(input.pointer.dx as i8 as u8);
            self.state.track_y = self.state.track_y.wrapping_add(input.pointer.dy as i8 as u8);
        }

        let m68k_per_frame =
            (self.state.m68k_clock_hz * u64::from(self.cpu_speed_percent)) / (60 * 100);
        let z80_per_frame = self.state.z80_clock_hz / 60;
        let has_z80 = !self.state.z80_rom.is_empty();
        let has_sub_68k = self.state.has_sub_68k && !self.state.sub_rom.is_empty();
        let has_sub_z80 = self.state.has_sub_z80 && !self.state.sub_rom.is_empty();

        let a_start = self.cpua.cycles();
        let mut b_acc = 0u64;
        let mut z_acc = 0u64;
        let sample_cpu_start = self.sub_z80.cycles();
        let mut sz_acc = 0u64;
        let mut prev_sub_reset = self.state.sub_in_reset;

        for line in 0..SCANLINES_PER_FRAME {
            if line == VBLANK_LINE {
                if let Some(ref mut oj) = self.state.pc090 {
                    oj.eof_callback();
                }
                if render_video {
                    self.render_video();
                }
                if self.state.has_cchip {
                    self.state.update_cchip_inputs();
                }
                self.state.irq_vbl_a = true;
                self.state.irq_vbl_b = true;
                self.state.sub_z80_int = self.state.has_sub_z80;
                self.cpua.invalidate_irq_cache();
                self.cpub.invalidate_irq_cache();
            }

            let a_target =
                a_start + (m68k_per_frame * u64::from(line + 1)) / u64::from(SCANLINES_PER_FRAME);
            if self.cpua.cycles() < a_target {
                let mut bus = EarlyCpuABus(&mut self.state);
                crate::trace::run_m68k(&mut self.cpua, &mut bus, a_target, |_| true);
            }

            if has_sub_68k {
                let b_next =
                    (m68k_per_frame * u64::from(line + 1)) / u64::from(SCANLINES_PER_FRAME);
                let b_delta = b_next - b_acc;
                b_acc = b_next;
                if prev_sub_reset && !self.state.sub_in_reset {
                    let mut bus = EarlyCpuBBus(&mut self.state);
                    self.cpub.reset(&mut bus);
                    self.cpub.set_cycles(0);
                }
                prev_sub_reset = self.state.sub_in_reset;
                if !self.state.sub_in_reset {
                    let b_target = self.cpub.cycles() + b_delta;
                    let mut bus = EarlyCpuBBus(&mut self.state);
                    self.cpub.run(&mut bus, b_target);
                }
            }

            if has_sub_z80 {
                let sz_next =
                    (4_000_000u64 / 60 * u64::from(line + 1)) / u64::from(SCANLINES_PER_FRAME);
                let sz_delta = sz_next - sz_acc;
                sz_acc = sz_next;
                let sz_target = self.sub_z80.cycles() + sz_delta;
                let mut sbus = OpwolfbSubBus(&mut self.state);
                self.sub_z80.run(&mut sbus, sz_target);
            }

            if !self.state.adpcm_prog.is_empty() {
                let target = (4_000_000u64 / 60 * u64::from(line + 1))
                    / u64::from(SCANLINES_PER_FRAME)
                    + sample_cpu_start;
                let mut bus = DariusSampleBus(&mut self.state);
                self.sub_z80.run(&mut bus, target);
            }

            if self.state.z80_reset_requested {
                self.state.z80_reset_requested = false;
                self.z80.reset();
                self.state.z80_bank = 0;
                self.state.last_z80_cycle = self.z80.cycles();
                self.state.synth_cycle_rem = 0;
                self.state.syt_prev_nmi = false;
            }

            let z_next = (z80_per_frame * u64::from(line + 1)) / u64::from(SCANLINES_PER_FRAME);
            let z_delta = z_next - z_acc;
            z_acc = z_next;
            if has_z80 && !self.state.syt.sound_reset {
                let z_target = self.z80.cycles() + z_delta;
                let mut zbus = EarlyZ80Bus(&mut self.state);
                self.z80.run(&mut zbus, z_target);
            }
        }

        let end_z80 = if has_z80 && !self.state.syt.sound_reset {
            self.z80.cycles()
        } else {
            self.state.last_z80_cycle + z80_per_frame
        };
        self.state.catch_up_audio(end_z80);

        self.audio_sample_rem += u64::from(DEFAULT_SAMPLE_RATE);
        let out_frames = (self.audio_sample_rem / 60) as usize;
        self.audio_sample_rem %= 60;

        if render_audio {
            self.mixer.begin_frame(out_frames);
            self.mixer.mix_resampled_stereo(&self.state.stereo_buf, DOUBLE);
            if !self.state.voice.buf.is_empty() {
                let gain = if self.state.kind == BoardKind::Darius { 1.0 } else { 0.60 };
                self.mixer.mix_resampled_stereo(&self.state.voice.buf, route(gain, MSM5205));
            }
            let _ = self.mixer.finish_frame(false);
        }
    }

    fn reset(&mut self) {
        self.state.reset();
        self.cpua = M68kCpu::new();
        {
            let mut bus = EarlyCpuABus(&mut self.state);
            self.cpua.reset(&mut bus);
        }
        self.cpua.set_cycles(0);
        self.cpub = M68kCpu::new();
        if self.state.has_sub_68k && !self.state.sub_rom.is_empty() {
            let mut bus = EarlyCpuBBus(&mut self.state);
            self.cpub.reset(&mut bus);
        }
        self.cpub.set_cycles(0);
        self.z80 = crate::z80::power_on();
        self.z80.reset();
        self.sub_z80 = crate::z80::power_on();
        self.sub_z80.reset();
        self.mixer.reset();
        self.audio_sample_rem = 0;
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: self.fb.width(), height: self.fb.height(), rgba: self.fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.cpu_speed_percent = config.cpu_speed_percent.clamp(25, 400);
        self.state.apply_config(config);
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"TE68", 6, |io, ver| {
            self.cpua.state(io);
            self.cpub.state(io);
            self.z80.state(io);
            self.sub_z80.state(io);
            io.bytes(&mut self.state.main_ram);
            io.bytes(&mut self.state.sub_ram);
            io.bytes(&mut self.state.shared_ram);
            io.bytes(&mut self.state.extra_ram);
            state_u16_slice(io, &mut self.state.spriteram);
            if !self.state.fg_ram.is_empty() {
                state_u16_slice(io, &mut self.state.fg_ram);
            }
            if !self.state.x1_ylow.is_empty() {
                io.bytes(&mut self.state.x1_ylow);
                io.bytes(&mut self.state.x1_ctrl);
                state_u16_slice(io, &mut self.state.x1_code);
            }
            if !self.state.volfied_vram.is_empty() {
                state_u16_slice(io, &mut self.state.volfied_vram);
                self.state.volfied_ctrl.state(io);
                self.state.volfied_mask.state(io);
                state_u16_slice(io, &mut self.state.volfied_pal);
            }
            if let Some(ref mut p) = self.state.pc080 {
                p.state(io);
            }
            if let Some(ref mut p) = self.state.pc090 {
                p.state(io);
            }
            if let Some(ref mut v) = self.state.vco {
                v.state(io);
            }
            for s in &mut self.state.scn {
                s.state(io);
            }
            for p in &mut self.state.pal {
                p.state(io);
            }
            self.state.syt.state(io);
            self.state.ioc.state(io);
            self.state.cchip.state(io);
            self.state.eeprom.state(io);
            self.state.cpua_ctrl.state(io);
            self.state.sub_in_reset.state(io);
            self.state.coin_word.state(io);
            self.state.sprite_ctrl.state(io);
            self.state.sound_latch.state(io);
            self.state.adc_latch.state(io);
            self.state.adc_irq.state(io);
            if ver >= 3 {
                self.state.adc_due.state(io);
            } else if io.loading() {
                self.state.adc_due = u64::MAX;
            }
            if ver >= 4 {
                self.state.sub_z80_int.state(io);
            } else if io.loading() {
                self.state.sub_z80_int = false;
            }
            self.state.irq_vbl_a.state(io);
            self.state.irq_vbl_b.state(io);
            self.state.z80_reset_requested.state(io);
            self.state.syt_prev_nmi.state(io);
            if ver >= 2 {
                self.state.opwolf_coin_prev.state(io);
            } else if io.loading() {
                self.state.opwolf_coin_prev = 0;
            }
            self.state.track_x.state(io);
            self.state.track_y.state(io);
            io.bytes(&mut self.state.z80_ram);
            self.state.z80_bank.state(io);
            self.state.ym2610.state(io);
            self.state.ym2151.state(io);
            self.state.ym2203_a.state(io);
            self.state.ym2203_b.state(io);
            self.state.synth_cycle_rem.state(io);
            self.state.last_z80_cycle.state(io);
            self.audio_sample_rem.state(io);
            if ver >= 5 {
                for v in &mut self.state.opwolf_adpcm {
                    v.state(io);
                }
                io.bytes(&mut self.state.opwolf_vol);
                self.state.opwolf_adpcm_acc.state(io);
                if io.loading() {
                    self.state.opwolf_gain = self.state.opwolf_vol.map(tc0060dca_gain);
                }
            }
            if ver >= 6 {
                self.state.voice.state(io);
                self.state.darius.state(io);
                io.bytes(&mut self.state.opnb_pan);
            }
            self.mixer.state(io);
        });
    }

    fn nvram(&self) -> Option<&[u8]> {
        if self.state.has_eeprom { Some(&self.state.eeprom.data) } else { None }
    }

    fn load_nvram(&mut self, data: &[u8]) {
        if self.state.has_eeprom {
            self.state.eeprom.load(data);
        }
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.state.main_ram)
    }
}

/// Constructs a *Rastan* board driver instance.
///
/// # Errors
/// Returns an error if required ROM regions are missing.
pub fn create_rastan_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(Early68kBoard::new(BoardKind::Rastan, rom_set, config)?))
}

/// Constructs a Taito X-System board driver instance.
///
/// # Errors
/// Returns an error if required ROM regions are missing.
pub fn create_taito_x_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(Early68kBoard::new(BoardKind::TaitoX, rom_set, config)?))
}

/// Constructs a Taito H-System board driver instance.
///
/// # Errors
/// Returns an error if required ROM regions are missing.
pub fn create_taito_h_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(Early68kBoard::new(BoardKind::TaitoH, rom_set, config)?))
}

/// Constructs a *Rainbow Islands* board driver instance.
///
/// # Errors
/// Returns an error if required ROM regions are missing.
pub fn create_rbisland_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(Early68kBoard::new(BoardKind::Rbisland, rom_set, config)?))
}

/// Constructs an *Operation Wolf* board driver instance.
///
/// # Errors
/// Returns an error if required ROM regions are missing.
pub fn create_opwolf_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(Early68kBoard::new(BoardKind::Opwolf, rom_set, config)?))
}

/// Constructs an *Operation Thunderbolt* board driver instance.
///
/// # Errors
/// Returns an error if required ROM regions are missing.
pub fn create_othunder_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(Early68kBoard::new(BoardKind::Othunder, rom_set, config)?))
}

/// Constructs a *Volfied* board driver instance.
///
/// # Errors
/// Returns an error if required ROM regions are missing.
pub fn create_volfied_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(Early68kBoard::new(BoardKind::Volfied, rom_set, config)?))
}

/// Constructs a *Darius* board driver instance.
///
/// # Errors
/// Returns an error if required ROM regions are missing.
pub fn create_darius_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(Early68kBoard::new(BoardKind::Darius, rom_set, config)?))
}

/// Constructs a *The Ninja Warriors* / *Darius II* board driver instance.
///
/// # Errors
/// Returns an error if required ROM regions are missing.
pub fn create_ninjaw_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(Early68kBoard::new(BoardKind::Ninjaw, rom_set, config)?))
}

/// Constructs a *Warrior Blade* / *Sagaia* board driver instance.
///
/// # Errors
/// Returns an error if required ROM regions are missing.
pub fn create_warriorb_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(Early68kBoard::new(BoardKind::Warriorb, rom_set, config)?))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::taito::m68k_sub_mod::early68k_roms;
    use cab_rom::{EmptyRomSource, build_stored_zip, load_rom_set};

    #[test]
    fn opwolf_adpcm_voice_plays_from_start_to_end_and_round_trips() {
        let mut rom = vec![0u8; 0x40];
        rom[0x10..0x20].fill(0x77);
        let mut v = OpwolfAdpcm::default();
        v.msm.set_reset(true);
        for (off, data) in [(0, 0x01), (1, 0), (2, 0x02), (3, 0), (5, 0xFF), (4, 0)] {
            v.write(off, data);
        }
        assert_eq!((v.pos, v.end, v.msm.is_reset()), (0x10, 0x20, false));
        for _ in 0..16 {
            v.clock(&rom);
        }
        assert!(v.msm.signal() > 0, "positive nibbles raise the signal");
        for _ in 0..16 {
            v.clock(&rom);
        }
        assert!(v.msm.is_reset(), "the voice stops at its end");

        let mut io = StateIo::save();
        v.state(&mut io);
        let mut w = OpwolfAdpcm::default();
        let mut io = StateIo::load(io.into_bytes());
        w.state(&mut io);
        assert_eq!(
            (w.regs, w.pos, w.end, w.low, w.msm.signal()),
            (v.regs, v.pos, v.end, v.low, v.msm.signal())
        );
    }

    fn rbisland_desc() -> &'static RomSetDesc {
        early68k_roms::ROM_SETS
            .iter()
            .copied()
            .find(|d| d.shortname == "rbisland")
            .expect("rbisland descriptor missing")
    }

    fn build_synthetic_rbisland_zip(z80_rom: &[u8]) -> Vec<u8> {
        let mut main_rom = vec![0u8; 0x8_0000];
        // Reset stack = 0x10FF00, reset PC = 0x000100: BRA.S -2 (0x60FE)
        main_rom[0..8].copy_from_slice(&[0x00, 0x10, 0xFF, 0x00, 0x00, 0x00, 0x01, 0x00]);
        main_rom[0x100] = 0x60;
        main_rom[0x101] = 0xFE;
        let pc080 = vec![0u8; 0x8_0000];
        let pc090 = vec![0u8; 0xA_0000];
        let cchip = vec![0u8; 0x2000];
        let mut files: Vec<(&str, &[u8])> = Vec::new();
        for reg in rbisland_desc().regions {
            let src = match reg.name {
                "maincpu" => &main_rom[..],
                "audiocpu" => z80_rom,
                "pc080sn" => &pc080[..],
                "pc090oj" => &pc090[..],
                "cchip" => &cchip[..],
                _ => continue,
            };
            for e in reg.entries {
                files.push((e.name, &src[e.offset..e.offset + e.size]));
            }
        }
        build_stored_zip(&files)
    }

    #[test]
    fn rbisland_ym2151_ct_bank_maps_16k_banks_1_to_3_and_plays_fm_audio() {
        // Build a 64 KiB Z80 ROM where banks 1..3 hold distinct markers and a YM2151 key-on routine
        // in bank 1 (ROM offset 0x4000). With the old off-by-one banking, CT=1 mapped 0x8000 instead
        // of 0x4000 and never executed the FM setup routine.
        let mut z80_rom = vec![0x76u8; 0x1_0000]; // HALT everywhere by default
        // Fixed ROM at 0x0000: select YM2151 reg 0x1B = 0x40 (CT=1 -> bank 1 at 0x4000), then JP 0x4000.
        let boot: &[u8] = &[
            0x3E, 0x1B, // LD A, 0x1B
            0x32, 0x00, 0x90, // LD (0x9000), A
            0x3E, 0x40, // LD A, 0x40 (CT1=1, CT2=0 -> bank 1)
            0x32, 0x01, 0x90, // LD (0x9001), A
            0xC3, 0x00, 0x40, // JP 0x4000
        ];
        z80_rom[0..boot.len()].copy_from_slice(boot);

        // Bank 1 (0x4000): configure YM2151 ch 0 algo 7, pan L+R, KC=0x4A, op0 TL=0, AR=31, key-on.
        let bank1_code: &[u8] = &[
            0x21, 0x00, 0x90, // LD HL, 0x9000
            0x36, 0x20, 0x23, 0x36, 0xC7, 0x2B, // reg 0x20 = 0xC7 (L+R, algo 7)
            0x36, 0x28, 0x23, 0x36, 0x4A, 0x2B, // reg 0x28 = 0x4A (KC)
            0x36, 0x40, 0x23, 0x36, 0x01, 0x2B, // reg 0x40 = 0x01 (MUL=1)
            0x36, 0x60, 0x23, 0x36, 0x00, 0x2B, // reg 0x60 = 0x00 (TL=0)
            0x36, 0x80, 0x23, 0x36, 0x1F, 0x2B, // reg 0x80 = 0x1F (AR=31)
            0x36, 0xE0, 0x23, 0x36, 0x0F, 0x2B, // reg 0xE0 = 0x0F (RR=15)
            0x36, 0x08, 0x23, 0x36, 0x78, 0x2B, // reg 0x08 = 0x78 (key on all ops ch 0)
            0x76, // HALT
        ];
        z80_rom[0x4000..0x4000 + bank1_code.len()].copy_from_slice(bank1_code);
        // Put distinct markers at bank 2 and bank 3.
        z80_rom[0x8000] = 0x22;
        z80_rom[0xC000] = 0x33;

        let zip = build_synthetic_rbisland_zip(&z80_rom);
        let loaded = load_rom_set(rbisland_desc(), &zip, &EmptyRomSource).unwrap();
        let mut drv =
            Early68kBoard::new(BoardKind::Rbisland, &loaded, &DriverConfig::default()).unwrap();

        let input = FrameInput::default();
        let mut peak = 0i32;
        for _ in 0..4 {
            drv.step_frame(&input, false, true);
            for &s in drv.audio_samples() {
                peak = peak.max(i32::from(s).abs());
            }
        }
        assert_eq!(drv.state.z80_bank, 1);
        assert!(peak > 500, "expected active YM2151 FM audio from bank 1, got peak={peak}");

        // Verify banks 2 and 3 read from ROM offsets 0x8000 and 0xC000.
        drv.state.z80_bank = 2;
        assert_eq!(drv.state.read_z80_rom(0x4000), 0x22);
        drv.state.z80_bank = 3;
        assert_eq!(drv.state.read_z80_rom(0x4000), 0x33);
    }

    #[test]
    fn rbisland_cchip_inputs_match_hardware_bits_without_tilt_on_up() {
        let z80_rom = vec![0x76u8; 0x1_0000];
        let zip = build_synthetic_rbisland_zip(&z80_rom);
        let loaded = load_rom_set(rbisland_desc(), &zip, &EmptyRomSource).unwrap();
        let mut drv =
            Early68kBoard::new(BoardKind::Rbisland, &loaded, &DriverConfig::default()).unwrap();

        let mut input = FrameInput::default();
        input.pads[0] = ArcadePad(
            ArcadePad::COIN
                | ArcadePad::START
                | ArcadePad::UP
                | ArcadePad::LEFT
                | ArcadePad::BTN1
                | ArcadePad::BTN2,
        );
        drv.state.input = input;
        drv.state.update_cchip_inputs();

        assert_eq!(drv.state.cchip.sram[0x003] & 0x40, 0, "START1 must drive 800007 bit 6 low");
        assert_eq!(drv.state.cchip.sram[0x004] & 0x01, 0x01, "COIN1 must drive 800009 bit 0 high");
        assert_eq!(
            drv.state.cchip.sram[0x005] & 0x01,
            0x01,
            "UP must never assert TILT (80000B bit 0 low)"
        );
        assert_eq!(drv.state.cchip.sram[0x005] & 0x10, 0, "LEFT must drive 80000B bit 4 low");
        assert_eq!(drv.state.cchip.sram[0x005] & 0x40, 0, "BTN1 must drive 80000B bit 6 low");
        assert_eq!(drv.state.cchip.sram[0x005] & 0x80, 0, "BTN2 must drive 80000B bit 7 low");
    }

    #[test]
    fn rbisland_local_rom_coin_start_gameplay_and_music() {
        let Ok(dir) = std::env::var("CABEMU_TEST_ROMS") else {
            eprintln!(
                "skipping rbisland_local_rom_coin_start_gameplay_and_music: set CABEMU_TEST_ROMS"
            );
            return;
        };
        let path = std::path::Path::new(&dir).join("rbisland.zip");
        let Ok(bytes) = std::fs::read(&path) else {
            eprintln!("skipping rbisland: not found at {}", path.display());
            return;
        };
        let loaded = load_rom_set(rbisland_desc(), &bytes, &EmptyRomSource).unwrap();
        let mut drv =
            Early68kBoard::new(BoardKind::Rbisland, &loaded, &DriverConfig::default()).unwrap();

        let blank = FrameInput::default();
        let mut coin = FrameInput::default();
        coin.pads[0] = ArcadePad(ArcadePad::COIN);
        let mut start = FrameInput::default();
        start.pads[0] = ArcadePad(ArcadePad::START);
        let mut play = FrameInput::default();
        play.pads[0] = ArcadePad(ArcadePad::RIGHT | ArcadePad::BTN1);

        let mut peak_post_start = 0i32;
        let mut gameplay_non_black = 0usize;
        for f in 0..1760 {
            let inp = if (1150..1158).contains(&f) {
                &coin
            } else if (1620..1630).contains(&f) {
                &start
            } else if f >= 1660 && (f / 20) % 2 == 0 {
                &play
            } else {
                &blank
            };
            let rv = matches!(f, 1599 | 1640 | 1750);
            drv.step_frame(inp, rv, f >= 1620);
            if f >= 1620 {
                for &s in drv.audio_samples() {
                    peak_post_start = peak_post_start.max(i32::from(s).abs());
                }
            }
            if f == 1750 {
                gameplay_non_black = drv
                    .video_frame()
                    .rgba
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .filter(|p| p[0] > 4 || p[1] > 4 || p[2] > 4)
                    .count();
            }
        }
        assert!(
            peak_post_start > 500,
            "expected active YM2151 gameplay music, got peak={peak_post_start}"
        );
        assert!(
            gameplay_non_black > 5000,
            "expected active Round 1 gameplay screen, got non_black={gameplay_non_black}"
        );
    }

    #[test]
    fn taito_x_superman_cchip_bank1_and_x1_001_yoffsets() {
        let desc = early68k_roms::ROM_SETS
            .iter()
            .copied()
            .find(|d| d.shortname == "superman")
            .expect("superman descriptor missing");
        let mut eprom = vec![0u8; 0x2000];
        let prologue = [0x4E, 0x56, 0x00, 0x00, 0x48, 0xE7, 0x01, 0x00];
        eprom[0x80..0x88].copy_from_slice(&prologue);
        eprom[0x17F] = 0x75;
        let main_rom = vec![0u8; 0x8_0000];
        let audio_rom = vec![0u8; 0x1_0000];
        let gfx1 = vec![0xFFu8; 0x20_0000];
        let adpcm = vec![0u8; 0x8_0000];
        let mut files: Vec<(&str, &[u8])> = Vec::new();
        for reg in desc.regions {
            let src = match reg.name {
                "maincpu" => &main_rom[..],
                "audiocpu" => &audio_rom[..],
                "gfx1" => &gfx1[..],
                "ymsnd:adpcma" => &adpcm[..],
                "cchip:cchip_eprom" => &eprom[..],
                _ => continue,
            };
            for e in reg.entries {
                files.push((e.name, &src[e.offset..e.offset + e.size]));
            }
        }
        let zip = build_stored_zip(&files);
        let rom_set = load_rom_set(desc, &zip, &EmptyRomSource).unwrap();
        let mut drv =
            Early68kBoard::new(BoardKind::TaitoX, &rom_set, &DriverConfig::default()).unwrap();

        // Trigger bank 2 offset 2 handshake (0x34) and verify bank 1 receives the 256-byte routine.
        drv.state.write_cpua_word(0x90_0C00, 2, 0x00FF);
        drv.state.write_cpua_word(0x90_0004, 0x34, 0x00FF);
        assert_eq!(&drv.state.cchip.sram[0x800..0x803], b"GWK");
        assert_eq!(&drv.state.cchip.sram[0x400..0x408], &prologue);
        assert_eq!(drv.state.cchip.sram[0x4FF], 0x75);

        // Verify X1-001 noflip FG sprite uses +0x0E offset (not -0x12).
        // Palette entry 15 (color 0, pixel 15) = bright white.
        drv.state.pal[0].direct_w(15, 0x7FFF, 0xFFFF);
        drv.state.x1_ctrl[0] = 0x00; // flip = false
        drv.state.x1_ctrl[1] = 0x40; // numcol = 0, bank = 0
        drv.state.x1_code[0] = 0x0000; // tile 0
        drv.state.x1_code[0x200] = 16; // sx = 16, color = 0
        drv.state.x1_ylow[0] = 0xD2; // sy_raw = (0xD2 + 0x0E) & 0xFF = 0xE0 -> dy = 256 - 224 - 8 = 24
        drv.render_taito_x();
        let w = drv.fb.width() as usize;
        let px_at_24 = drv.fb.rgba()[(24 * w + 16) * 4];
        let px_at_0 = drv.fb.rgba()[16 * 4];
        assert!(px_at_24 > 200, "expected FG sprite at y=24 with noflip +0x0E offset");
        assert_eq!(px_at_0, 0, "sprite must not land at wrong y=0 offset");
    }
}
