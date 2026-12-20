//! Taito B-System arcade board driver (`taito_b`).
//!
//! Covers all 15 board layouts (`pbobble`, `spacedx`, `spacedxo`, `qzshowby`,
//! `masterw`, `nastar`/`rastsag2`, `ashura`, `crimec`, `rambo3`, `rambo3p`,
//! `hitice`, `viofight`, `tetrist`, `tetrista`, `selfeena`, `silentd`,
//! `ryujin`, and `sbm`) on Motorola 68000 + `TC0180VCU` + Z80 sound board
//! (`YM2610` or `YM2203` + optional `OKI6295`) + `TC0140SYT`/`PC060HA` +
//! `TC0220IOC`/`TC0040IOC`/`TC0510NIO`/`TC0640FIO` + 93C46 EEPROM.
//!
//! Hardware architecture derived from audited MAME `mame0289`
//! (`src/mame/taito/taito_b.cpp`, `taito_b.h`, `taito_b_v.cpp` [GPL-2.0+];
//! `tc0180vcu.cpp`, `tc0180vcu.h`, `taitoio.cpp` [BSD-3-Clause]).

use std::cell::Cell;

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::levels::{MSM6295, YM2203_FM, YM2203_SSG, half, route};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_m68000::{Bus as M68kBus, Cpu as M68kCpu};
use forge_oki6295::Oki6295;
use forge_state::{StateIo, Stateful};
use forge_ym2203::Ym2203;
use forge_ym2610::Ym2610;
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use crate::cps1::eeprom::Eeprom93c46;
use crate::taito::chips::{
    PaletteFormat, Tc0110Pcr, Tc0140Syt, Tc0180Vcu, Tc0220Ioc, opnb, pal4bit, pal5bit,
    state_u16_slice,
};
use crate::taito::ports::Ports;
use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput, VideoFrame};

/// Board driver identifier for Taito B-System hardware.
pub const DRIVER_ID: &str = "taito_b";

/// The input ports `taito_b_input_ports.tsv` lists, in its column order.
const TB_PORT_TAGS: [&str; 5] = ["DSWA", "DSWB", "IN0", "IN1", "IN2"];
const TB_PORTS: &str = include_str!("taito_b_input_ports.tsv");

const SCREEN_WIDTH: usize = 320;
const SCREEN_HEIGHT: usize = 224;
const VIS_Y: i32 = 16;
/// Lines a frame (`taito_b.cpp`: 64*8 x 32*8 at 60 Hz) and from INTH to INTL.
const FRAME_LINES: u64 = 256;
const INTL_LINES: u64 = 8;

/// Memory map and hardware personality variant for Taito B-System boards.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum BoardVariant {
    Rastsag2,
    Masterw,
    Crimec,
    Tetrist,
    Tetrista,
    Hitice,
    Rambo3,
    Rambo3p,
    Pbobble,
    Spacedxo,
    Qzshowby,
    Viofight,
    Selfeena,
    Silentd,
    Sbm,
}

/// Sound board topology for Taito B-System.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SoundTopology {
    /// 4 MHz Z80 + 8 MHz YM2610/B (`sound_map`: YM at `0xE000`, SYT at `0xE200`, bank at `0xF200`).
    Ym2610,
    /// 6 MHz Z80 + 3 MHz YM2203 (`masterw_sound_map`: YM at `0x9000`, SYT at `0xA000`).
    Ym2203,
    /// 6 MHz Z80 + 3 MHz YM2203 + OKI6295 at `0xB000` (`viofight_sound_map`).
    Ym2203Oki,
}

#[derive(Clone, Copy)]
struct BoardSpec {
    variant: BoardVariant,
    m68k_clock_hz: u64,
    z80_clock_hz: u64,
    sound: SoundTopology,
    inth_irq: u8,
    intl_irq: u8,
    pal_5bit_rgbx: bool,
    fb_cb: u16,
    bg_cb: u16,
    fg_cb: u16,
    tx_cb: u16,
    has_eeprom: bool,
    is_quiz: bool,
}

fn spec_for(shortname: &str) -> BoardSpec {
    let base = |variant, inth_irq, intl_irq, pal_5bit_rgbx, cb: (u16, u16, u16, u16)| BoardSpec {
        variant,
        m68k_clock_hz: 12_000_000,
        z80_clock_hz: 4_000_000,
        sound: SoundTopology::Ym2610,
        inth_irq,
        intl_irq,
        pal_5bit_rgbx,
        fb_cb: cb.0,
        bg_cb: cb.1,
        fg_cb: cb.2,
        tx_cb: cb.3,
        has_eeprom: false,
        is_quiz: false,
    };

    match shortname {
        "masterw" | "masterwu" | "masterwj" | "yukiwo" => {
            let mut s = base(BoardVariant::Masterw, 5, 4, false, (0x10, 0x30, 0x20, 0x00));
            s.z80_clock_hz = 6_000_000;
            s.sound = SoundTopology::Ym2203;
            s
        }
        "crimec" | "crimecu" | "crimecj" => {
            base(BoardVariant::Crimec, 5, 3, false, (0x80, 0x00, 0x40, 0xC0))
        }
        "tetrist" => base(BoardVariant::Tetrist, 4, 2, true, (0x40, 0xC0, 0x80, 0x00)),
        "tetrista" => {
            let mut s = base(BoardVariant::Tetrista, 5, 4, true, (0x10, 0x30, 0x20, 0x00));
            s.z80_clock_hz = 6_000_000;
            s.sound = SoundTopology::Ym2203;
            s
        }
        "hitice" | "hiticerb" | "hiticej" => {
            let mut s = base(BoardVariant::Hitice, 4, 6, false, (0x40, 0xC0, 0x80, 0x00));
            s.z80_clock_hz = 6_000_000;
            s.sound = SoundTopology::Ym2203Oki;
            s
        }
        "rambo3p" => base(BoardVariant::Rambo3p, 6, 1, false, (0x40, 0xC0, 0x80, 0x00)),
        "rambo3" | "rambo3u" => base(BoardVariant::Rambo3, 6, 1, false, (0x10, 0x30, 0x20, 0x00)),
        "pbobble" | "bublbust" | "spacedx" | "spacedxj" => {
            let mut s = base(BoardVariant::Pbobble, 3, 5, true, (0x80, 0x00, 0x40, 0xC0));
            s.has_eeprom = true;
            s
        }
        "spacedxo" => base(BoardVariant::Spacedxo, 6, 4, true, (0x10, 0x30, 0x20, 0x00)),
        "qzshowby" => {
            let mut s = base(BoardVariant::Qzshowby, 3, 5, true, (0x80, 0x00, 0x40, 0xC0));
            s.m68k_clock_hz = 16_000_000;
            s.has_eeprom = true;
            s.is_quiz = true;
            s
        }
        "viofight" | "viofightu" | "viofightj" => {
            let mut s = base(BoardVariant::Viofight, 4, 1, false, (0x10, 0x30, 0x20, 0x00));
            s.z80_clock_hz = 6_000_000;
            s.sound = SoundTopology::Ym2203Oki;
            s
        }
        "selfeena" | "ryujina" => {
            base(BoardVariant::Selfeena, 6, 4, true, (0x10, 0x30, 0x20, 0x00))
        }
        "silentd" | "silentdj" | "silentdu" | "ryujin" => {
            base(BoardVariant::Silentd, 6, 4, true, (0x10, 0x30, 0x20, 0x00))
        }
        "sbm" | "sbmj" => base(BoardVariant::Sbm, 4, 5, false, (0x40, 0xC0, 0x80, 0x00)),
        _ => base(BoardVariant::Rastsag2, 4, 2, false, (0x40, 0xC0, 0x80, 0x00)),
    }
}

/// Decodes a Taito B palette word into RGBA8888 (`RGBx_444` or `RRRRGGGGBBBBRGBx`).
#[inline]
fn decode_taitob_color(val: u16, is_5bit: bool) -> [u8; 4] {
    if is_5bit {
        let r = ((val >> 11) & 0x1E) | ((val >> 3) & 1);
        let g = ((val >> 7) & 0x1E) | ((val >> 2) & 1);
        let b = ((val >> 3) & 0x1E) | ((val >> 1) & 1);
        [pal5bit(r), pal5bit(g), pal5bit(b), 0xFF]
    } else {
        [pal4bit(val >> 12), pal4bit(val >> 8), pal4bit(val >> 4), 0xFF]
    }
}

/// The MB87078's electronic volume, four channels of which the boards use the second: 0 to -31.5 dB in
/// steps of 0.5 dB, or -32 dB, or nothing.
#[derive(Clone, Copy, Default)]
struct Mb87078 {
    /// The channel chosen and its control bits.
    select: u8,
    level: [u8; 4],
    control: [u8; 4],
}

impl Mb87078 {
    fn write(&mut self, select: bool, data: u8) {
        let ch = usize::from(if select { data } else { self.select } & 3);
        if select {
            self.select = data;
            self.control[ch] = data & 0x1C;
        } else {
            self.level[ch] = data & 0x3F;
        }
    }

    fn state(&mut self, io: &mut StateIo) {
        self.select.state(io);
        io.bytes(&mut self.level);
        io.bytes(&mut self.control);
    }

    /// The gain of the sound chip in 1/256.
    fn gain(&self) -> i32 {
        let [_, control, ..] = self.control;
        let steps = match control {
            c if c & 0x04 == 0 => return 0,
            c if c & 0x08 != 0 => 0,
            c if c & 0x10 != 0 => 64,
            _ => 0x3F - self.level[1],
        };
        (256.0 * 10.0_f64.powf(-0.5 * f64::from(steps) / 20.0)) as i32
    }
}

struct TaitoBState {
    spec: BoardSpec,
    main_rom: Vec<u8>,
    main_ram: Vec<u8>,
    vcu: Tc0180Vcu,
    palette: Tc0110Pcr,
    syt: Tc0140Syt,
    ioc: Tc0220Ioc,
    eeprom: Eeprom93c46,
    eep_latch: u16,
    p34_coin_ctrl: u16,
    volume: Mb87078,

    // Hit the Ice optional pixel overlay RAM (512x512 bytes) + 3 scroll words.
    pixel_ram: Vec<u16>,
    pixel_scroll: [u16; 4],

    // Z80 sound subsystem.
    z80_rom: Vec<u8>,
    z80_ram: Vec<u8>,
    z80_bank: u8,
    ym2610: Ym2610,
    ym2203: Ym2203,
    oki: Oki6295,
    adpcm_a: Vec<u8>,
    adpcm_b: Vec<u8>,
    oki_rom: Vec<u8>,
    synth_cycle_rem: u64,
    last_z80_cycle: u64,
    /// Board time on the Z80 clock less the Z80's cycles: time passes while it is held in reset.
    z80_skew: u64,
    /// Set by a `TC0140SYT` comm access: the Z80 catches up before the 68000 goes on.
    sync_req: bool,
    oki_cycle_rem: u64,
    render_audio: bool,
    stereo_buf: Vec<i16>,
    oki_buf: Vec<i16>,

    // Pending 68000 IRQ levels and live inputs.
    /// The 68000's interrupt lines (INTH and INTL at the board's levels).
    irqs: crate::m68k::Irqs,
    z80_reset_requested: bool,
    syt_prev_nmi: bool,
    input: FrameInput,
    /// The game's input ports as MAME defines them (`taito_b_input_ports.tsv`), when listed.
    ports: Option<Ports>,
    dsw_a: u8,
    dsw_b: u8,
    track_x: [i16; 2],
    track_y: [i16; 2],
}

impl TaitoBState {
    fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let spec = spec_for(rom_set.desc.shortname);
        let main_rom = rom_set.require_region("maincpu")?.to_vec();
        let vcu_rom = rom_set.require_region("tc0180vcu")?;
        let z80_rom = rom_set.region("audiocpu").unwrap_or(&[]).to_vec();
        let adpcm_a = rom_set.region("ymsnd:adpcma").unwrap_or(&[]).to_vec();
        let adpcm_b = rom_set.region("ymsnd:adpcmb").unwrap_or(&[]).to_vec();
        let oki_rom = rom_set.region("oki").unwrap_or(&[]).to_vec();

        let mut vcu = Tc0180Vcu::new(vcu_rom);
        vcu.fb_color_base = spec.fb_cb << 4;
        vcu.bg_color_base = spec.bg_cb;
        vcu.fg_color_base = spec.fg_cb;
        vcu.tx_color_base = spec.tx_cb;

        let pixel_ram =
            if spec.variant == BoardVariant::Hitice { vec![0u16; 0x4_0000] } else { Vec::new() };

        let mut st = Self {
            spec,
            main_rom,
            main_ram: vec![0u8; 0x1_0000],
            vcu,
            palette: Tc0110Pcr::new(0, PaletteFormat::Rgbx444),
            syt: Tc0140Syt::new(),
            ioc: Tc0220Ioc::new(),
            eeprom: Eeprom93c46::new(true),
            eep_latch: 0,
            p34_coin_ctrl: 0,
            volume: Mb87078::default(),
            pixel_ram,
            pixel_scroll: [0; 4],
            z80_rom,
            z80_ram: vec![0u8; 0x2000],
            z80_bank: 0,
            ym2610: opnb(0.375),
            ym2203: Ym2203::new(),
            oki: Oki6295::new(true),
            adpcm_a,
            adpcm_b,
            oki_rom,
            synth_cycle_rem: 0,
            last_z80_cycle: 0,
            z80_skew: 0,
            sync_req: false,
            oki_cycle_rem: 0,
            render_audio: false,
            stereo_buf: Vec::with_capacity(2048),
            oki_buf: Vec::with_capacity(1024),
            irqs: crate::m68k::Irqs::default(),
            z80_reset_requested: false,
            syt_prev_nmi: false,
            input: FrameInput::default(),
            ports: Ports::find(TB_PORTS, &TB_PORT_TAGS, rom_set.desc.shortname)
                .or_else(|| Ports::find(TB_PORTS, &TB_PORT_TAGS, rom_set.desc.parent?)),
            dsw_a: 0xFF,
            dsw_b: 0xFF,
            track_x: [0; 2],
            track_y: [0; 2],
        };
        st.apply_config(config);
        Ok(st)
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        let idle = FrameInput::default();
        let def =
            |p: usize| self.ports.as_ref().filter(|t| t.has(p)).map_or(0xFF, |t| t.read(p, &idle));
        self.dsw_a = if config.dip_a != 0 { config.dip_a } else { def(0) };
        self.dsw_b = if config.dip_b != 0 { config.dip_b } else { def(1) };
        if config.free_play {
            self.dsw_a &= !0x30;
        }
    }

    fn reset(&mut self) {
        self.main_ram.fill(0);
        self.vcu.reset();
        self.palette.reset();
        self.syt.reset();
        self.ioc.reset();
        self.eeprom.reset_bus();
        self.eep_latch = 0;
        self.p34_coin_ctrl = 0;
        self.volume = Mb87078::default();
        self.pixel_ram.fill(0);
        self.pixel_scroll = [0; 4];
        self.z80_ram.fill(0);
        self.z80_bank = 0;
        self.ym2610.reset();
        self.ym2203.reset();
        self.oki.reset();
        self.synth_cycle_rem = 0;
        self.last_z80_cycle = 0;
        self.z80_skew = 0;
        self.sync_req = false;
        self.oki_cycle_rem = 0;
        self.stereo_buf.clear();
        self.oki_buf.clear();
        self.irqs = crate::m68k::Irqs::default();
        self.z80_reset_requested = false;
        self.syt_prev_nmi = false;
        self.track_x = [0; 2];
        self.track_y = [0; 2];
    }

    fn player_joy_byte(&self, player: usize) -> u8 {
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
        if p.has(ArcadePad::BTN1) {
            v &= !0x10;
        }
        if p.has(ArcadePad::BTN2) {
            v &= !0x20;
        }
        if p.has(ArcadePad::BTN3) {
            v &= !0x40;
        }
        if p.has(ArcadePad::BTN4) {
            v &= !0x80;
        }
        v
    }

    fn system_in2_byte(&self) -> u8 {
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
            v &= !0x40;
        }
        if p2.has(ArcadePad::START) {
            v &= !0x80;
        }
        v
    }

    fn read_tc0640fio(&self, offset: usize) -> u8 {
        let p1 = self.input.pads[0];
        let p2 = self.input.pads[1];
        let p3 = self.input.pads[2];
        let p4 = self.input.pads[3];
        match offset & 7 {
            0 => {
                // SERVICE (bit 7 = test/service active low)
                let mut v = 0xFFu8;
                if self.input.service_active || p1.has(ArcadePad::TEST) {
                    v &= !0x80;
                }
                v
            }
            1 => {
                // COIN (bit 0 = EEPROM DO active high; bits 4..7 = coins 1..4 active low)
                let mut v = 0xFEu8;
                if self.eeprom.output() {
                    v |= 0x01;
                }
                if p1.has(ArcadePad::COIN) {
                    v &= !0x10;
                }
                if p2.has(ArcadePad::COIN) {
                    v &= !0x20;
                }
                if p3.has(ArcadePad::COIN) {
                    v &= !0x40;
                }
                if p4.has(ArcadePad::COIN) {
                    v &= !0x80;
                }
                v
            }
            2 => {
                // START
                let mut v = 0xFFu8;
                if p1.has(ArcadePad::SERVICE) {
                    v &= !0x02;
                }
                if p1.has(ArcadePad::START) {
                    v &= !0x10;
                }
                if p2.has(ArcadePad::START) {
                    v &= !0x20;
                }
                if p3.has(ArcadePad::START) {
                    v &= !0x40;
                }
                if p4.has(ArcadePad::START) {
                    v &= !0x80;
                }
                v
            }
            3 => {
                // P1_P2_A (buttons)
                let mut v = 0xFFu8;
                if p1.has(ArcadePad::BTN1) {
                    v &= !0x01;
                }
                if p1.has(ArcadePad::BTN2) {
                    v &= !0x02;
                }
                if p1.has(ArcadePad::BTN3) {
                    v &= !0x04;
                }
                if self.spec.is_quiz && p1.has(ArcadePad::BTN4) {
                    v &= !0x08;
                }
                if p2.has(ArcadePad::BTN1) {
                    v &= !0x10;
                }
                if p2.has(ArcadePad::BTN2) {
                    v &= !0x20;
                }
                if p2.has(ArcadePad::BTN3) {
                    v &= !0x40;
                }
                if self.spec.is_quiz && p2.has(ArcadePad::BTN4) {
                    v &= !0x80;
                }
                v
            }
            4 => self.ioc.regs[4],
            7 => {
                // P1_P2_B (directions)
                let mut v = 0xFFu8;
                if p1.has(ArcadePad::UP) {
                    v &= !0x01;
                }
                if p1.has(ArcadePad::DOWN) {
                    v &= !0x02;
                }
                if p1.has(ArcadePad::LEFT) {
                    v &= !0x04;
                }
                if p1.has(ArcadePad::RIGHT) {
                    v &= !0x08;
                }
                if p2.has(ArcadePad::UP) {
                    v &= !0x10;
                }
                if p2.has(ArcadePad::DOWN) {
                    v &= !0x20;
                }
                if p2.has(ArcadePad::LEFT) {
                    v &= !0x40;
                }
                if p2.has(ArcadePad::RIGHT) {
                    v &= !0x80;
                }
                v
            }
            _ => 0xFF,
        }
    }

    fn read_ioc_byte(&self, offset: usize) -> u8 {
        let mut dswa = self.dsw_a;
        if self.input.service_active || self.input.pads[0].has(ArcadePad::TEST) {
            dswa &= !0x04;
        }
        self.ioc.read(
            offset,
            dswa,
            self.dsw_b,
            self.player_joy_byte(0),
            self.player_joy_byte(1),
            self.system_in2_byte(),
        )
    }

    fn read_tc0040_byte(&self, offset: usize) -> u8 {
        let mut dswa = self.dsw_a;
        if self.input.service_active || self.input.pads[0].has(ArcadePad::TEST) {
            dswa &= !0x04;
        }
        self.ioc.read_tc0040(
            offset,
            dswa,
            self.dsw_b,
            self.player_joy_byte(0),
            self.player_joy_byte(1),
            self.system_in2_byte(),
        )
    }

    fn read_syt(&mut self, byte_off: u32) -> u16 {
        // MAME lets the sound CPU catch up after a comm access (`taitosnd.cpp`).
        self.sync_req |= (byte_off & 2) != 0;
        if (byte_off & 2) != 0 { u16::from(self.syt.master_comm_r()) << 8 } else { 0xFFFF }
    }

    fn write_syt(&mut self, byte_off: u32, data: u16, mask: u16) {
        if (mask & 0xFF00) == 0 {
            return;
        }
        self.sync_req |= (byte_off & 2) != 0;
        let b = (data >> 8) as u8;
        if (byte_off & 2) == 0 {
            self.syt.master_port_w(b);
        } else if self.syt.master_comm_w(b) {
            self.z80_reset_requested = true;
        }
    }

    fn write_eeprom(&mut self, data: u16, mask: u16) {
        self.eep_latch = (self.eep_latch & !mask) | (data & mask);
        if (mask & 0xFF00) != 0 {
            let b = (data >> 8) as u8;
            let di = (b & 0x04) != 0;
            let clk = (b & 0x08) != 0;
            let cs = (b & 0x10) != 0;
            self.eeprom.wire(cs, clk, di);
        }
    }

    #[inline]
    fn read_ram_word(&self, off: usize) -> u16 {
        let idx = off & 0xFFFE;
        u16::from_be_bytes([self.main_ram[idx], self.main_ram[idx + 1]])
    }

    #[inline]
    fn write_ram_word(&mut self, off: usize, data: u16, mask: u16) {
        let idx = off & 0xFFFE;
        if (mask & 0xFF00) != 0 {
            self.main_ram[idx] = (data >> 8) as u8;
        }
        if (mask & 0x00FF) != 0 {
            self.main_ram[idx + 1] = data as u8;
        }
    }

    fn read_m68k_word(&mut self, addr: u32) -> u16 {
        let a = addr & 0x00FF_FFFE;
        let rom_end =
            if self.spec.variant == BoardVariant::Qzshowby { 0x10_0000 } else { 0x08_0000 };
        if a < rom_end {
            let idx = (a as usize) % self.main_rom.len().max(2);
            return u16::from_be_bytes([
                self.main_rom.get(idx).copied().unwrap_or(0xFF),
                self.main_rom.get(idx + 1).copied().unwrap_or(0xFF),
            ]);
        }

        match self.spec.variant {
            BoardVariant::Rastsag2 => match a {
                0x20_0000..=0x20_1FFE => self.palette.direct_r(((a - 0x20_0000) >> 1) as usize),
                0x40_0000..=0x47_FFFE => self.vcu.read_word(a - 0x40_0000),
                0x60_0000..=0x60_7FFE => self.read_ram_word((a - 0x60_0000) as usize),
                0x80_0000..=0x80_0002 => self.read_syt(a - 0x80_0000),
                0xA0_0000..=0xA0_000E => {
                    u16::from(self.read_ioc_byte(((a - 0xA0_0000) >> 1) as usize)) << 8
                }
                _ => 0xFFFF,
            },
            BoardVariant::Masterw => match a {
                0x20_0000..=0x20_3FFE => self.read_ram_word((a - 0x20_0000) as usize),
                0x40_0000..=0x47_FFFE => self.vcu.read_word(a - 0x40_0000),
                0x60_0000..=0x60_1FFE => self.palette.direct_r(((a - 0x60_0000) >> 1) as usize),
                0x80_0000..=0x80_0002 => {
                    u16::from(self.read_tc0040_byte(((a - 0x80_0000) >> 1) as usize)) << 8
                }
                0xA0_0000..=0xA0_0002 => self.read_syt(a - 0xA0_0000),
                _ => 0xFFFF,
            },
            BoardVariant::Crimec => match a {
                0x20_0000..=0x20_000E => {
                    u16::from(self.read_ioc_byte(((a - 0x20_0000) >> 1) as usize)) << 8
                }
                0x40_0000..=0x47_FFFE => self.vcu.read_word(a - 0x40_0000),
                0x60_0000..=0x60_0002 => self.read_syt(a - 0x60_0000),
                0x80_0000..=0x80_1FFE => self.palette.direct_r(((a - 0x80_0000) >> 1) as usize),
                0xA0_0000..=0xA0_FFFE => self.read_ram_word((a - 0xA0_0000) as usize),
                _ => 0xFFFF,
            },
            BoardVariant::Tetrist => match a {
                0x20_0000..=0x20_0002 => self.read_syt(a - 0x20_0000),
                0x40_0000..=0x47_FFFE => self.vcu.read_word(a - 0x40_0000),
                0x60_0000..=0x60_000E => {
                    u16::from(self.read_ioc_byte(((a - 0x60_0000) >> 1) as usize)) << 8
                }
                0x80_0000..=0x80_7FFE => self.read_ram_word((a - 0x80_0000) as usize),
                0xA0_0000..=0xA0_1FFE => self.palette.direct_r(((a - 0xA0_0000) >> 1) as usize),
                _ => 0xFFFF,
            },
            BoardVariant::Tetrista => match a {
                0x20_0000..=0x20_1FFE => self.palette.direct_r(((a - 0x20_0000) >> 1) as usize),
                0x40_0000..=0x47_FFFE => self.vcu.read_word(a - 0x40_0000),
                0x60_0000..=0x60_0002 => {
                    u16::from(self.read_tc0040_byte(((a - 0x60_0000) >> 1) as usize)) << 8
                }
                0x80_0000..=0x80_3FFE => self.read_ram_word((a - 0x80_0000) as usize),
                0xA0_0000..=0xA0_0002 => self.read_syt(a - 0xA0_0000),
                _ => 0xFFFF,
            },
            BoardVariant::Hitice => match a {
                0x40_0000..=0x47_FFFE => self.vcu.read_word(a - 0x40_0000),
                0x60_0000..=0x60_000E => {
                    u16::from(self.read_ioc_byte(((a - 0x60_0000) >> 1) as usize)) << 8
                }
                0x61_0000 => {
                    (u16::from(self.player_joy_byte(2)) << 8) | u16::from(self.player_joy_byte(3))
                }
                0x70_0000..=0x70_0002 => self.read_syt(a - 0x70_0000),
                0x80_0000..=0x80_3FFE => self.read_ram_word((a - 0x80_0000) as usize),
                0xA0_0000..=0xA0_1FFE => self.palette.direct_r(((a - 0xA0_0000) >> 1) as usize),
                0xB0_0000..=0xB7_FFFE => {
                    self.pixel_ram.get(((a - 0xB0_0000) >> 1) as usize).copied().unwrap_or(0)
                }
                _ => 0xFFFF,
            },
            BoardVariant::Rambo3 | BoardVariant::Rambo3p => match a {
                0x20_0000..=0x20_0002 => self.read_syt(a - 0x20_0000),
                0x40_0000..=0x47_FFFE => self.vcu.read_word(a - 0x40_0000),
                0x60_0000..=0x60_000E => {
                    u16::from(self.read_ioc_byte(((a - 0x60_0000) >> 1) as usize)) << 8
                }
                0x60_0010 => ((self.track_x[0] as u16) & 0xFF) << 8,
                0x60_0012 => self.track_x[0] as u16,
                0x60_0014 => ((self.track_y[0] as u16) & 0xFF) << 8,
                0x60_0016 => self.track_y[0] as u16,
                0x60_0018 => ((self.track_x[1] as u16) & 0xFF) << 8,
                0x60_001A => self.track_x[1] as u16,
                0x60_001C => ((self.track_y[1] as u16) & 0xFF) << 8,
                0x60_001E => self.track_y[1] as u16,
                0x80_0000..=0x80_3FFE => self.read_ram_word((a - 0x80_0000) as usize),
                0xA0_0000..=0xA0_1FFE => self.palette.direct_r(((a - 0xA0_0000) >> 1) as usize),
                _ => 0xFFFF,
            },
            BoardVariant::Pbobble => match a {
                0x40_0000..=0x47_FFFE => self.vcu.read_word(a - 0x40_0000),
                0x50_0000..=0x50_000E => {
                    u16::from(self.read_tc0640fio(((a - 0x50_0000) >> 1) as usize)) << 8
                }
                0x50_0024 | 0x50_002E => 0xFFFF,
                0x50_0026 => self.eep_latch,
                0x70_0000..=0x70_0002 => self.read_syt(a - 0x70_0000),
                0x80_0000..=0x80_1FFE => self.palette.direct_r(((a - 0x80_0000) >> 1) as usize),
                0x90_0000..=0x90_FFFE => self.read_ram_word((a - 0x90_0000) as usize),
                _ => 0xFFFF,
            },
            BoardVariant::Spacedxo => match a {
                0x10_0000..=0x10_0002 => self.read_syt(a - 0x10_0000),
                0x20_0000..=0x20_000E => {
                    u16::from(self.read_ioc_byte(((a - 0x20_0000) >> 1) as usize))
                }
                0x21_0000 | 0x22_0000 | 0x23_0000 => 0xFFFF,
                0x30_0000..=0x30_1FFE => self.palette.direct_r(((a - 0x30_0000) >> 1) as usize),
                0x40_0000..=0x40_FFFE => self.read_ram_word((a - 0x40_0000) as usize),
                0x50_0000..=0x57_FFFE => self.vcu.read_word(a - 0x50_0000),
                _ => 0xFFFF,
            },
            BoardVariant::Qzshowby => match a {
                0x20_0000..=0x20_000E => {
                    u16::from(self.read_tc0640fio(((a - 0x20_0000) >> 1) as usize)) << 8
                }
                0x20_0024 | 0x20_002E => 0xFFFF,
                0x20_0028 => self.p34_coin_ctrl,
                0x40_0000..=0x47_FFFE => self.vcu.read_word(a - 0x40_0000),
                0x60_0000..=0x60_0002 => self.read_syt(a - 0x60_0000),
                0x80_0000..=0x80_1FFE => self.palette.direct_r(((a - 0x80_0000) >> 1) as usize),
                0x90_0000..=0x90_FFFE => self.read_ram_word((a - 0x90_0000) as usize),
                _ => 0xFFFF,
            },
            BoardVariant::Viofight => match a {
                0x20_0000..=0x20_0002 => self.read_syt(a - 0x20_0000),
                0x40_0000..=0x47_FFFE => self.vcu.read_word(a - 0x40_0000),
                0x60_0000..=0x60_1FFE => self.palette.direct_r(((a - 0x60_0000) >> 1) as usize),
                0x80_0000..=0x80_000E => {
                    u16::from(self.read_ioc_byte(((a - 0x80_0000) >> 1) as usize)) << 8
                }
                0xA0_0000..=0xA0_3FFE => self.read_ram_word((a - 0xA0_0000) as usize),
                _ => 0xFFFF,
            },
            BoardVariant::Selfeena => match a {
                0x10_0000..=0x10_3FFE => self.read_ram_word((a - 0x10_0000) as usize),
                0x20_0000..=0x27_FFFE => self.vcu.read_word(a - 0x20_0000),
                0x30_0000..=0x30_1FFE => self.palette.direct_r(((a - 0x30_0000) >> 1) as usize),
                0x40_0000..=0x40_000E => {
                    u16::from(self.read_ioc_byte(((a - 0x40_0000) >> 1) as usize)) << 8
                }
                0x41_0000..=0x41_000E => {
                    u16::from(self.read_ioc_byte(((a - 0x41_0000) >> 1) as usize)) << 8
                }
                0x50_0000..=0x50_0002 => self.read_syt(a - 0x50_0000),
                _ => 0xFFFF,
            },
            BoardVariant::Silentd => match a {
                0x10_0000..=0x10_0002 => self.read_syt(a - 0x10_0000),
                0x20_0000..=0x20_000E => {
                    u16::from(self.read_ioc_byte(((a - 0x20_0000) >> 1) as usize))
                }
                0x21_0000 => u16::from(self.player_joy_byte(2)),
                0x22_0000 => u16::from(self.player_joy_byte(3)),
                0x23_0000 => 0xFFFF,
                0x30_0000..=0x30_1FFE => self.palette.direct_r(((a - 0x30_0000) >> 1) as usize),
                0x40_0000..=0x40_3FFE => self.read_ram_word((a - 0x40_0000) as usize),
                0x50_0000..=0x57_FFFE => self.vcu.read_word(a - 0x50_0000),
                _ => 0xFFFF,
            },
            BoardVariant::Sbm => match a {
                0x10_0000..=0x10_FFFE => self.read_ram_word((a - 0x10_0000) as usize),
                0x20_0000..=0x20_1FFE => self.palette.direct_r(((a - 0x20_0000) >> 1) as usize),
                0x30_0000..=0x30_000E => {
                    let off = (((a - 0x30_0000) >> 1) as usize) ^ 1;
                    u16::from(self.read_ioc_byte(off))
                }
                0x32_0000..=0x32_0002 => self.read_syt(a - 0x32_0000),
                0x90_0000..=0x97_FFFE => self.vcu.read_word(a - 0x90_0000),
                _ => 0xFFFF,
            },
        }
    }

    fn write_m68k_word(&mut self, addr: u32, data: u16, mask: u16) {
        let a = addr & 0x00FF_FFFE;
        match self.spec.variant {
            BoardVariant::Rastsag2 => match a {
                0x20_0000..=0x20_1FFE => {
                    self.palette.direct_w(((a - 0x20_0000) >> 1) as usize, data, mask);
                }
                0x40_0000..=0x47_FFFE => self.vcu.write_word(a - 0x40_0000, data, mask),
                0x60_0000..=0x60_7FFE => self.write_ram_word((a - 0x60_0000) as usize, data, mask),
                0x80_0000..=0x80_0002 => self.write_syt(a - 0x80_0000, data, mask),
                0xA0_0000..=0xA0_000E if (mask & 0xFF00) != 0 => {
                    self.ioc.write(((a - 0xA0_0000) >> 1) as usize, (data >> 8) as u8);
                }
                _ => {}
            },
            BoardVariant::Masterw => match a {
                0x20_0000..=0x20_3FFE => self.write_ram_word((a - 0x20_0000) as usize, data, mask),
                0x40_0000..=0x47_FFFE => self.vcu.write_word(a - 0x40_0000, data, mask),
                0x60_0000..=0x60_1FFE => {
                    self.palette.direct_w(((a - 0x60_0000) >> 1) as usize, data, mask);
                }
                0x80_0000..=0x80_0002 if (mask & 0xFF00) != 0 => {
                    self.ioc.write_tc0040(((a - 0x80_0000) >> 1) as usize, (data >> 8) as u8);
                }
                0xA0_0000..=0xA0_0002 => self.write_syt(a - 0xA0_0000, data, mask),
                _ => {}
            },
            BoardVariant::Crimec => match a {
                0x20_0000..=0x20_000E if (mask & 0xFF00) != 0 => {
                    self.ioc.write(((a - 0x20_0000) >> 1) as usize, (data >> 8) as u8);
                }
                0x40_0000..=0x47_FFFE => self.vcu.write_word(a - 0x40_0000, data, mask),
                0x60_0000..=0x60_0002 => self.write_syt(a - 0x60_0000, data, mask),
                0x80_0000..=0x80_1FFE => {
                    self.palette.direct_w(((a - 0x80_0000) >> 1) as usize, data, mask);
                }
                0xA0_0000..=0xA0_FFFE => self.write_ram_word((a - 0xA0_0000) as usize, data, mask),
                _ => {}
            },
            BoardVariant::Tetrist => match a {
                0x20_0000..=0x20_0002 => self.write_syt(a - 0x20_0000, data, mask),
                0x40_0000..=0x47_FFFE => self.vcu.write_word(a - 0x40_0000, data, mask),
                0x60_0000..=0x60_000E if (mask & 0xFF00) != 0 => {
                    self.ioc.write(((a - 0x60_0000) >> 1) as usize, (data >> 8) as u8);
                }
                0x80_0000..=0x80_7FFE => self.write_ram_word((a - 0x80_0000) as usize, data, mask),
                0xA0_0000..=0xA0_1FFE => {
                    self.palette.direct_w(((a - 0xA0_0000) >> 1) as usize, data, mask);
                }
                _ => {}
            },
            BoardVariant::Tetrista => match a {
                0x20_0000..=0x20_1FFE => {
                    self.palette.direct_w(((a - 0x20_0000) >> 1) as usize, data, mask);
                }
                0x40_0000..=0x47_FFFE => self.vcu.write_word(a - 0x40_0000, data, mask),
                0x60_0000..=0x60_0002 if (mask & 0xFF00) != 0 => {
                    self.ioc.write_tc0040(((a - 0x60_0000) >> 1) as usize, (data >> 8) as u8);
                }
                0x80_0000..=0x80_3FFE => self.write_ram_word((a - 0x80_0000) as usize, data, mask),
                0xA0_0000..=0xA0_0002 => self.write_syt(a - 0xA0_0000, data, mask),
                _ => {}
            },
            BoardVariant::Hitice => match a {
                0x40_0000..=0x47_FFFE => self.vcu.write_word(a - 0x40_0000, data, mask),
                0x60_0000..=0x60_000E if (mask & 0xFF00) != 0 => {
                    self.ioc.write(((a - 0x60_0000) >> 1) as usize, (data >> 8) as u8);
                }
                0x70_0000..=0x70_0002 => self.write_syt(a - 0x70_0000, data, mask),
                0x80_0000..=0x80_3FFE => self.write_ram_word((a - 0x80_0000) as usize, data, mask),
                0xA0_0000..=0xA0_1FFE => {
                    self.palette.direct_w(((a - 0xA0_0000) >> 1) as usize, data, mask);
                }
                0xB0_0000..=0xB7_FFFE => {
                    let idx = ((a - 0xB0_0000) >> 1) as usize;
                    if let Some(slot) = self.pixel_ram.get_mut(idx) {
                        *slot = (*slot & !mask) | (data & mask);
                    }
                }
                0xBF_FFF0..=0xBF_FFF6 => {
                    let idx = ((a - 0xBF_FFF0) >> 1) as usize;
                    if idx < self.pixel_scroll.len() {
                        self.pixel_scroll[idx] = (self.pixel_scroll[idx] & !mask) | (data & mask);
                    }
                }
                _ => {}
            },
            BoardVariant::Rambo3 | BoardVariant::Rambo3p => match a {
                0x20_0000..=0x20_0002 => self.write_syt(a - 0x20_0000, data, mask),
                0x40_0000..=0x47_FFFE => self.vcu.write_word(a - 0x40_0000, data, mask),
                0x60_0000..=0x60_000E if (mask & 0xFF00) != 0 => {
                    self.ioc.write(((a - 0x60_0000) >> 1) as usize, (data >> 8) as u8);
                }
                0x80_0000..=0x80_3FFE => self.write_ram_word((a - 0x80_0000) as usize, data, mask),
                0xA0_0000..=0xA0_1FFE => {
                    self.palette.direct_w(((a - 0xA0_0000) >> 1) as usize, data, mask);
                }
                _ => {}
            },
            BoardVariant::Pbobble => match a {
                0x40_0000..=0x47_FFFE => self.vcu.write_word(a - 0x40_0000, data, mask),
                0x50_0000..=0x50_000E => {
                    let b = if (mask & 0xFF00) != 0 { (data >> 8) as u8 } else { data as u8 };
                    self.ioc.write(((a - 0x50_0000) >> 1) as usize, b);
                }
                0x50_0026 => self.write_eeprom(data, mask),
                0x50_0028 => {
                    self.p34_coin_ctrl = (self.p34_coin_ctrl & !mask) | (data & mask);
                }
                0x60_0000..=0x60_0002 if (mask & 0xFF00) != 0 => {
                    self.volume.write((a & 2) != 0, (data >> 8) as u8);
                }
                0x70_0000..=0x70_0002 => self.write_syt(a - 0x70_0000, data, mask),
                0x80_0000..=0x80_1FFE => {
                    self.palette.direct_w(((a - 0x80_0000) >> 1) as usize, data, mask);
                }
                0x90_0000..=0x90_FFFE => self.write_ram_word((a - 0x90_0000) as usize, data, mask),
                _ => {}
            },
            BoardVariant::Spacedxo => match a {
                0x10_0000..=0x10_0002 => self.write_syt(a - 0x10_0000, data, mask),
                0x20_0000..=0x20_000E => {
                    let b = if (mask & 0x00FF) != 0 { data as u8 } else { (data >> 8) as u8 };
                    self.ioc.write(((a - 0x20_0000) >> 1) as usize, b);
                }
                0x30_0000..=0x30_1FFE => {
                    self.palette.direct_w(((a - 0x30_0000) >> 1) as usize, data, mask);
                }
                0x40_0000..=0x40_FFFE => self.write_ram_word((a - 0x40_0000) as usize, data, mask),
                0x50_0000..=0x57_FFFE => self.vcu.write_word(a - 0x50_0000, data, mask),
                _ => {}
            },
            BoardVariant::Qzshowby => match a {
                0x20_0000..=0x20_000E => {
                    let b = if (mask & 0xFF00) != 0 { (data >> 8) as u8 } else { data as u8 };
                    self.ioc.write(((a - 0x20_0000) >> 1) as usize, b);
                }
                0x20_0026 => self.write_eeprom(data, mask),
                0x20_0028 => {
                    self.p34_coin_ctrl = (self.p34_coin_ctrl & !mask) | (data & mask);
                }
                0x40_0000..=0x47_FFFE => self.vcu.write_word(a - 0x40_0000, data, mask),
                0x60_0000..=0x60_0002 => self.write_syt(a - 0x60_0000, data, mask),
                0x70_0000..=0x70_0002 if (mask & 0xFF00) != 0 => {
                    self.volume.write((a & 2) != 0, (data >> 8) as u8);
                }
                0x80_0000..=0x80_1FFE => {
                    self.palette.direct_w(((a - 0x80_0000) >> 1) as usize, data, mask);
                }
                0x90_0000..=0x90_FFFE => self.write_ram_word((a - 0x90_0000) as usize, data, mask),
                _ => {}
            },
            BoardVariant::Viofight => match a {
                0x20_0000..=0x20_0002 => self.write_syt(a - 0x20_0000, data, mask),
                0x40_0000..=0x47_FFFE => self.vcu.write_word(a - 0x40_0000, data, mask),
                0x60_0000..=0x60_1FFE => {
                    self.palette.direct_w(((a - 0x60_0000) >> 1) as usize, data, mask);
                }
                0x80_0000..=0x80_000E if (mask & 0xFF00) != 0 => {
                    self.ioc.write(((a - 0x80_0000) >> 1) as usize, (data >> 8) as u8);
                }
                0xA0_0000..=0xA0_3FFE => self.write_ram_word((a - 0xA0_0000) as usize, data, mask),
                _ => {}
            },
            BoardVariant::Selfeena => match a {
                0x10_0000..=0x10_3FFE => self.write_ram_word((a - 0x10_0000) as usize, data, mask),
                0x20_0000..=0x27_FFFE => self.vcu.write_word(a - 0x20_0000, data, mask),
                0x30_0000..=0x30_1FFE => {
                    self.palette.direct_w(((a - 0x30_0000) >> 1) as usize, data, mask);
                }
                0x40_0000..=0x40_000E if (mask & 0xFF00) != 0 => {
                    self.ioc.write(((a - 0x40_0000) >> 1) as usize, (data >> 8) as u8);
                }
                0x41_0000..=0x41_000E if (mask & 0xFF00) != 0 => {
                    self.ioc.write(((a - 0x41_0000) >> 1) as usize, (data >> 8) as u8);
                }
                0x50_0000..=0x50_0002 => self.write_syt(a - 0x50_0000, data, mask),
                _ => {}
            },
            BoardVariant::Silentd => match a {
                0x10_0000..=0x10_0002 => self.write_syt(a - 0x10_0000, data, mask),
                0x20_0000..=0x20_000E if (mask & 0x00FF) != 0 => {
                    self.ioc.write(((a - 0x20_0000) >> 1) as usize, data as u8);
                }
                0x30_0000..=0x30_1FFE => {
                    self.palette.direct_w(((a - 0x30_0000) >> 1) as usize, data, mask);
                }
                0x40_0000..=0x40_3FFE => self.write_ram_word((a - 0x40_0000) as usize, data, mask),
                0x50_0000..=0x57_FFFE => self.vcu.write_word(a - 0x50_0000, data, mask),
                _ => {}
            },
            BoardVariant::Sbm => match a {
                0x10_0000..=0x10_FFFE => self.write_ram_word((a - 0x10_0000) as usize, data, mask),
                0x20_0000..=0x20_1FFE => {
                    self.palette.direct_w(((a - 0x20_0000) >> 1) as usize, data, mask);
                }
                0x30_0000..=0x30_000E if (mask & 0x00FF) != 0 => {
                    let off = (((a - 0x30_0000) >> 1) as usize) ^ 1;
                    self.ioc.write(off, data as u8);
                }
                0x32_0000..=0x32_0002 => self.write_syt(a - 0x32_0000, data, mask),
                0x90_0000..=0x97_FFFE => self.vcu.write_word(a - 0x90_0000, data, mask),
                _ => {}
            },
        }
    }

    fn catch_up_audio(&mut self, z80_at: u64) {
        if z80_at <= self.last_z80_cycle {
            return;
        }
        let dz = z80_at - self.last_z80_cycle;
        self.last_z80_cycle = z80_at;

        let (synth_hz, clocks_per_sample): (u64, u64) = match self.spec.sound {
            SoundTopology::Ym2610 => (8_000_000, 144),
            SoundTopology::Ym2203 | SoundTopology::Ym2203Oki => {
                (3_000_000, u64::from(self.ym2203.prescaler.clocks_per_sample()))
            }
        };
        let denom = self.spec.z80_clock_hz * clocks_per_sample;
        let total = u128::from(self.synth_cycle_rem) + u128::from(dz) * u128::from(synth_hz);
        let samples = (total / u128::from(denom)) as u32;
        self.synth_cycle_rem = (total % u128::from(denom)) as u64;

        if samples > 0 {
            if !self.render_audio {
                match self.spec.sound {
                    SoundTopology::Ym2610 => self.ym2610.step_timers_only(samples),
                    SoundTopology::Ym2203 | SoundTopology::Ym2203Oki => {
                        self.ym2203.step_timers_only(samples);
                    }
                }
            } else {
                let gain = match self.spec.variant {
                    BoardVariant::Pbobble | BoardVariant::Qzshowby => self.volume.gain(),
                    _ => 256,
                };
                for _ in 0..samples {
                    let (l, r) = match self.spec.sound {
                        SoundTopology::Ym2610 => {
                            let b_rom =
                                if self.adpcm_b.is_empty() { &self.adpcm_a } else { &self.adpcm_b };
                            self.ym2610.step_sample(&self.adpcm_a, b_rom)
                        }
                        SoundTopology::Ym2203 | SoundTopology::Ym2203Oki => {
                            let s = half(self.ym2203.step_sample_mixed(
                                route(0.80, YM2203_FM),
                                route(0.25, YM2203_SSG),
                            ));
                            (s, s)
                        }
                    };
                    let at = |s: i16| ((i32::from(s) * gain) >> 8) as i16;
                    self.stereo_buf.push(at(l));
                    self.stereo_buf.push(at(r));
                }
            }
        }

        if self.spec.sound == SoundTopology::Ym2203Oki && !self.oki_rom.is_empty() {
            let oki_denom = self.spec.z80_clock_hz * u64::from(self.oki.clocks_per_sample());
            let oki_total = u128::from(self.oki_cycle_rem) + u128::from(dz) * 1_056_000u128;
            let oki_samples = (oki_total / u128::from(oki_denom)) as u32;
            self.oki_cycle_rem = (oki_total % u128::from(oki_denom)) as u64;
            for _ in 0..oki_samples {
                let s = self.oki.step_sample(&self.oki_rom);
                if self.render_audio {
                    self.oki_buf.push(s);
                }
            }
        }
    }

    fn read_z80_rom(&self, addr: u16) -> u8 {
        if self.z80_rom.is_empty() {
            return 0xFF;
        }
        let idx = if addr < 0x4000 {
            usize::from(addr)
        } else {
            let bank_count = (self.z80_rom.len() / 0x4000).max(1);
            let b = usize::from(self.z80_bank) % bank_count;
            b * 0x4000 + usize::from(addr & 0x3FFF)
        };
        self.z80_rom.get(idx % self.z80_rom.len()).copied().unwrap_or(0xFF)
    }

    fn z80_irq(&self) -> bool {
        match self.spec.sound {
            SoundTopology::Ym2610 => self.ym2610.irq(),
            SoundTopology::Ym2203 | SoundTopology::Ym2203Oki => self.ym2203.irq(),
        }
    }
}

/// The 68000's bus; the cell, when given, is raised after a `TC0140SYT` comm access.
struct TaitoBM68kBus<'a>(&'a mut TaitoBState, Option<&'a Cell<bool>>);

impl TaitoBM68kBus<'_> {
    fn after_access(&mut self) {
        if self.0.sync_req {
            self.0.sync_req = false;
            if let Some(s) = self.1 {
                s.set(true);
            }
        }
    }
}

impl M68kBus for TaitoBM68kBus<'_> {
    fn read_byte(&mut self, addr: u32, _at: u64) -> u8 {
        let w = self.0.read_m68k_word(addr & !1);
        self.after_access();
        if (addr & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
    }

    fn read_word(&mut self, addr: u32, _at: u64) -> u16 {
        let w = self.0.read_m68k_word(addr);
        self.after_access();
        w
    }

    fn write_byte(&mut self, addr: u32, val: u8, _at: u64) {
        if (addr & 1) == 0 {
            self.0.write_m68k_word(addr & !1, u16::from(val) << 8, 0xFF00);
        } else {
            self.0.write_m68k_word(addr & !1, u16::from(val), 0x00FF);
        }
        self.after_access();
    }

    fn write_word(&mut self, addr: u32, val: u16, _at: u64) {
        self.0.write_m68k_word(addr, val, 0xFFFF);
        self.after_access();
    }

    fn ipl(&mut self, at: u64) -> u8 {
        self.0.irqs.ipl(at.saturating_sub(4))
    }

    fn ipl_sampled(&mut self, sample: u64, _at: u64) -> u8 {
        self.0.irqs.ipl(sample)
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        self.0.irqs.next(at)
    }

    fn acknowledge_interrupt(&mut self, level: u8, _at: u64) -> Option<u8> {
        self.0.irqs.clear(level);
        None
    }
}

struct TaitoBZ80Bus<'a>(&'a mut TaitoBState);

impl Z80Bus for TaitoBZ80Bus<'_> {
    fn read(&mut self, address: u16, at: u64) -> u8 {
        if address < 0x8000 {
            return self.0.read_z80_rom(address);
        }
        match self.0.spec.sound {
            SoundTopology::Ym2610 => match address {
                0xC000..=0xDFFF => self.0.z80_ram[usize::from(address - 0xC000)],
                0xE000..=0xE003 => {
                    self.0.catch_up_audio(at + self.0.z80_skew);
                    self.0.ym2610.read_port((address & 3) as u8)
                }
                0xE201 => {
                    let v = self.0.syt.slave_comm_r();
                    if !self.0.syt.nmi_asserted() {
                        self.0.syt_prev_nmi = false;
                    }
                    v
                }
                0xEA00 => 0x00,
                _ => 0xFF,
            },
            SoundTopology::Ym2203 | SoundTopology::Ym2203Oki => match address {
                0x8000..=0x8FFF => self.0.z80_ram[usize::from(address - 0x8000)],
                0x9000..=0x9001 => {
                    self.0.catch_up_audio(at + self.0.z80_skew);
                    self.0.ym2203.read_port((address & 1) as u8)
                }
                0xA001 => {
                    let v = self.0.syt.slave_comm_r();
                    if !self.0.syt.nmi_asserted() {
                        self.0.syt_prev_nmi = false;
                    }
                    v
                }
                0xB000..=0xB001 if self.0.spec.sound == SoundTopology::Ym2203Oki => {
                    self.0.catch_up_audio(at + self.0.z80_skew);
                    self.0.oki.read_status()
                }
                _ => 0xFF,
            },
        }
    }

    fn write(&mut self, address: u16, value: u8, at: u64) {
        match self.0.spec.sound {
            SoundTopology::Ym2610 => match address {
                0xC000..=0xDFFF => self.0.z80_ram[usize::from(address - 0xC000)] = value,
                0xE000..=0xE003 => {
                    self.0.catch_up_audio(at + self.0.z80_skew);
                    self.0.ym2610.write_port((address & 3) as u8, value);
                }
                0xE200 => self.0.syt.slave_port_w(value),
                0xE201 => self.0.syt.slave_comm_w(value),
                0xF200 => self.0.z80_bank = value & 0x03,
                _ => {}
            },
            SoundTopology::Ym2203 | SoundTopology::Ym2203Oki => match address {
                0x8000..=0x8FFF => self.0.z80_ram[usize::from(address - 0x8000)] = value,
                0x9000..=0x9001 => {
                    self.0.catch_up_audio(at + self.0.z80_skew);
                    let port = (address & 1) as u8;
                    if port == 1 && self.0.ym2203.addr == 0x0E {
                        self.0.z80_bank = value & 0x03;
                    }
                    self.0.ym2203.write_port(port, value);
                }
                0xA000 => self.0.syt.slave_port_w(value),
                0xA001 => self.0.syt.slave_comm_w(value),
                0xB000..=0xB001 if self.0.spec.sound == SoundTopology::Ym2203Oki => {
                    self.0.catch_up_audio(at + self.0.z80_skew);
                    self.0.oki.write(value, &self.0.oki_rom);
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
        self.0.catch_up_audio(at + self.0.z80_skew);
        self.0.z80_irq()
    }

    fn nmi(&mut self, _at: u64) -> bool {
        let cur = self.0.syt.nmi_asserted();
        let edge = cur && !self.0.syt_prev_nmi;
        self.0.syt_prev_nmi = cur;
        edge
    }

    fn next_nmi(&mut self, at: u64) -> u64 {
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

/// Complete Taito B-System arcade board driver.
pub struct TaitoBBoard {
    desc: &'static RomSetDesc,
    state: TaitoBState,
    m68k: M68kCpu,
    z80: Z80Cpu,
    indexed: Vec<u16>,
    fb: Framebuffer,
    mixer: AudioMixer,
    audio_sample_rem: u64,
    cpu_speed_percent: u32,
}

impl TaitoBBoard {
    /// Creates a new Taito B-System board instance from `rom_set` and `config`.
    ///
    /// # Errors
    /// Returns an error if required ROM regions are missing.
    pub fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let state = TaitoBState::new(rom_set, config)?;
        let mut board = Self {
            desc: rom_set.desc,
            state,
            m68k: M68kCpu::new(),
            z80: crate::z80::power_on(),
            indexed: vec![0u16; SCREEN_WIDTH * SCREEN_HEIGHT],
            fb: Framebuffer::new(SCREEN_WIDTH as u32, SCREEN_HEIGHT as u32),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            audio_sample_rem: 0,
            cpu_speed_percent: config.cpu_speed_percent.clamp(25, 400),
        };
        board.reset();
        Ok(board)
    }

    /// The Z80 clock's time at 68000 cycle `m68k` (both count from power on).
    fn z80_time_of(&self, m68k: u64, clock: u64) -> u64 {
        (u128::from(m68k) * u128::from(self.state.spec.z80_clock_hz) / u128::from(clock)) as u64
    }

    /// Runs the 68000 to `until` in MAME's 1/600 s scheduling quanta (`taito_b.cpp`), the Z80
    /// catching up after each and after every `TC0140SYT` comm access (`taitosnd.cpp`).
    fn run_m68k(&mut self, until: u64, clock: u64) {
        let sync = Cell::new(false);
        while self.m68k.cycles() < until {
            let (_, quantum) = crate::frame::bounds_rate(self.m68k.cycles(), clock, 600, 1);
            sync.set(false);
            {
                let mut bus = TaitoBM68kBus(&mut self.state, Some(&sync));
                crate::trace::run_m68k(&mut self.m68k, &mut bus, until.min(quantum), |_| {
                    !sync.get()
                });
            }
            let now = self.z80_time_of(self.m68k.cycles(), clock);
            self.run_z80_to(now);
        }
    }

    /// Runs the Z80 to board time `target` on its clock; held in reset, its time passes
    /// without it.
    fn run_z80_to(&mut self, target: u64) {
        if self.state.z80_reset_requested {
            self.state.z80_reset_requested = false;
            self.z80.reset();
            self.state.z80_bank = 0;
            self.state.syt_prev_nmi = false;
        }
        let now = self.z80.cycles() + self.state.z80_skew;
        if self.state.z80_rom.is_empty() || self.state.syt.sound_reset {
            self.state.z80_skew += target.saturating_sub(now);
        } else if target > now {
            let until = target - self.state.z80_skew;
            let mut zbus = TaitoBZ80Bus(&mut self.state);
            crate::trace::run_z80_as("audiocpu", &mut self.z80, &mut zbus, until);
        }
        let at = self.z80.cycles() + self.state.z80_skew;
        self.state.catch_up_audio(at);
    }

    fn render_video(&mut self) {
        if (self.state.vcu.video_control & 0x20) == 0 {
            self.indexed.fill(0);
        } else {
            self.state.vcu.render_screen(&mut self.indexed, SCREEN_WIDTH, SCREEN_HEIGHT, VIS_Y);
        }

        let is_5bit = self.state.spec.pal_5bit_rgbx;
        let dst = self.fb.rgba_mut();
        for (i, &pen) in self.indexed.iter().enumerate() {
            let raw = self.state.palette.ram[usize::from(pen & 0x0FFF)];
            let c = decode_taitob_color(raw, is_5bit);
            let off = i * 4;
            dst[off] = c[0];
            dst[off + 1] = c[1];
            dst[off + 2] = c[2];
            dst[off + 3] = 0xFF;
        }
    }
}

impl ArcadeDriver for TaitoBBoard {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        let snd = match self.state.spec.sound {
            SoundTopology::Ym2610 => "Z80 + YM2610",
            SoundTopology::Ym2203 => "Z80 + YM2203",
            SoundTopology::Ym2203Oki => "Z80 + YM2203 + OKI6295",
        };
        format!(
            "Taito B-System (68000 {} MHz + TC0180VCU + {snd})",
            self.state.spec.m68k_clock_hz / 1_000_000
        )
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.state.input = *input;
        self.state.render_audio = render_audio;
        self.state.stereo_buf.clear();
        self.state.oki_buf.clear();

        // Update Rambo 3 trackball counters from pointer delta if used.
        if matches!(self.state.spec.variant, BoardVariant::Rambo3 | BoardVariant::Rambo3p) {
            self.state.track_x[0] = self.state.track_x[0].wrapping_add(input.pointer.dx as i16);
            self.state.track_y[0] = self.state.track_y[0].wrapping_add(input.pointer.dy as i16);
        }

        // 60 Hz, 256 lines (`taito_b.cpp`); a frame starts at VBLANK (`crate::frame`). The
        // TC0180VCU raises INTH at VBLANK and drops it for INTL 8 lines later (`tc0180vcu.cpp`).
        let clock = self.state.spec.m68k_clock_hz * u64::from(self.cpu_speed_percent) / 100;
        let (start, end) = crate::frame::bounds_rate(self.m68k.cycles(), clock, 60, 1);
        if start >= 0 {
            self.state.vcu.vblank_update(SCREEN_WIDTH, SCREEN_HEIGHT + VIS_Y as usize);
            let (inth, intl) = (self.state.spec.inth_irq, self.state.spec.intl_irq);
            self.state.irqs.raise_on(&mut self.m68k, inth, crate::frame::at(start, 0));
            let frame = end - start as u64;
            let intl_at = crate::frame::at(start, frame * INTL_LINES / FRAME_LINES);
            self.run_m68k(intl_at, clock);
            self.state.irqs.clear(inth);
            self.state.irqs.raise_on(&mut self.m68k, intl, intl_at);
        }
        self.run_m68k(end, clock);
        self.run_z80_to(self.z80_time_of(end + 1, clock));
        if render_video {
            self.render_video();
        }

        self.audio_sample_rem += u64::from(DEFAULT_SAMPLE_RATE);
        let out_frames = (self.audio_sample_rem / 60) as usize;
        self.audio_sample_rem %= 60;

        if render_audio {
            self.mixer.begin_frame(out_frames);
            // One speaker. The YM2203's samples are there twice, at half size.
            self.mixer.mix_resampled_sum(&self.state.stereo_buf, 256);
            if !self.state.oki_buf.is_empty() {
                self.mixer.mix_resampled_mono(&self.state.oki_buf, route(0.50, MSM6295));
            }
            let _ = self.mixer.finish_frame(false);
        }
    }

    fn reset(&mut self) {
        self.state.reset();
        self.m68k = M68kCpu::new();
        {
            let mut bus = TaitoBM68kBus(&mut self.state, None);
            crate::m68k::reset(&mut self.m68k, &mut bus);
        }
        self.z80 = crate::z80::power_on();
        self.z80.reset();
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
        io.section(*b"TAIB", 3, |io, v| {
            self.m68k.state(io);
            self.z80.state(io);
            io.bytes(&mut self.state.main_ram);
            self.state.vcu.state(io);
            self.state.palette.state(io);
            self.state.syt.state(io);
            self.state.ioc.state(io);
            self.state.eeprom.state(io);
            self.state.eep_latch.state(io);
            self.state.p34_coin_ctrl.state(io);
            if v >= 3 {
                self.state.volume.state(io);
            }
            if !self.state.pixel_ram.is_empty() {
                state_u16_slice(io, &mut self.state.pixel_ram);
                state_u16_slice(io, &mut self.state.pixel_scroll);
            }
            io.bytes(&mut self.state.z80_ram);
            self.state.z80_bank.state(io);
            self.state.ym2610.state(io);
            self.state.ym2203.state(io);
            self.state.oki.state(io);
            self.state.synth_cycle_rem.state(io);
            self.state.last_z80_cycle.state(io);
            self.state.oki_cycle_rem.state(io);
            if v >= 2 {
                self.state.irqs.held.state(io);
                for t in &mut self.state.irqs.at {
                    t.state(io);
                }
            } else {
                let (mut inth, mut intl) = (false, false);
                inth.state(io);
                intl.state(io);
                self.state.irqs = crate::m68k::Irqs::default();
                if inth {
                    self.state.irqs.raise(self.state.spec.inth_irq, 0);
                }
                if intl {
                    self.state.irqs.raise(self.state.spec.intl_irq, 0);
                }
            }
            self.state.z80_reset_requested.state(io);
            self.state.syt_prev_nmi.state(io);
            self.audio_sample_rem.state(io);
            self.mixer.state(io);
            if v >= 2 {
                self.state.z80_skew.state(io);
            } else {
                self.state.z80_skew = 0;
            }
        });
    }

    fn nvram(&self) -> Option<&[u8]> {
        if self.state.spec.has_eeprom { Some(&self.state.eeprom.data) } else { None }
    }

    fn load_nvram(&mut self, data: &[u8]) {
        if self.state.spec.has_eeprom {
            self.state.eeprom.load(data);
        }
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.state.main_ram)
    }
}

/// Registry constructor for [`TaitoBBoard`].
///
/// # Errors
/// Returns an error if required ROM regions cannot be loaded.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(TaitoBBoard::new(rom_set, config)?))
}
