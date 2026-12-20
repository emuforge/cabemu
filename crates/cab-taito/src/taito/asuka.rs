//! Taito Asuka arcade board driver (`taito_asuka`).
//!
//! Covers all 7 parent families and 31 sets (`bonzeadv`/`jigkmgri`, `asuka`,
//! `mofflott`, `cadash`, `galmedes`, `earthjkr`, and `eto`) built around a
//! Motorola 68000 + `TC0100SCN` + `PC090OJ` + `TC0110PCR` + Z80 audio CPU
//! (`YM2610` on `bonzeadv`; `YM2151` + optional `MSM5205` on all others),
//! clean-room `CChipHle` (`bonzeadv`), and HD64180/Z180 network/IO sub-CPU
//! (`cadash`).
//!
//! Hardware architecture derived from audited MAME `mame0289`
//! (`src/mame/taito/asuka.cpp` [BSD-3-Clause]).

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::levels::{MSM5205, YM2151, route};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_m68000::{Bus as M68kBus, Cpu as M68kCpu};
use forge_msm5205::{BitWidth, Msm5205};
use forge_state::{StateIo, Stateful};
use forge_ym2151::Ym2151;
use forge_ym2610::Ym2610;
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use super::cchip_prog;
use crate::taito::chips::{
    CChipGame, CChipHle, PaletteFormat, Pc090Oj, Tc0100Scn, Tc0110Pcr, Tc0140Syt, Tc0220Ioc,
    blit_indexed_to_fb, decode_8x8_4bpp_packed_msb, decode_16x16_4bpp_packed_msb, opnb,
};
use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput, VideoFrame};

/// Board driver identifier for Taito Asuka hardware.
pub const DRIVER_ID: &str = "taito_asuka";

const SCREEN_WIDTH: usize = 320;
const SCANLINES_PER_FRAME: u32 = 262;
const VBLANK_LINE: u32 = 240;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum AsukaVariant {
    Bonzeadv,
    Asuka,
    Mofflott,
    Cadash,
    Eto,
}

#[derive(Clone, Copy)]
struct AsukaSpec {
    variant: AsukaVariant,
    m68k_clock_hz: u64,
    z80_clock_hz: u64,
    uses_ym2610: bool,
    has_msm5205: bool,
    has_cchip: bool,
    has_sub_z180: bool,
    pal_format: PaletteFormat,
    scn_xoffs: i32,
    screen_height: usize,
    vis_y: i32,
    fixed_pri: bool,
}

fn spec_for(shortname: &str) -> AsukaSpec {
    if shortname.starts_with("bonzeadv") || shortname.starts_with("jigkmgri") {
        AsukaSpec {
            variant: AsukaVariant::Bonzeadv,
            m68k_clock_hz: 8_000_000,
            z80_clock_hz: 4_000_000,
            uses_ym2610: true,
            has_msm5205: false,
            has_cchip: true,
            has_sub_z180: false,
            pal_format: PaletteFormat::Xbgr555,
            scn_xoffs: 0,
            screen_height: 240,
            vis_y: 16,
            fixed_pri: false,
        }
    } else if shortname.starts_with("cadash") {
        AsukaSpec {
            variant: AsukaVariant::Cadash,
            m68k_clock_hz: 16_000_000,
            z80_clock_hz: 4_000_000,
            uses_ym2610: false,
            has_msm5205: false,
            has_cchip: false,
            has_sub_z180: true,
            pal_format: PaletteFormat::Xbgr444,
            scn_xoffs: 1,
            screen_height: 240,
            vis_y: 16,
            fixed_pri: false,
        }
    } else if shortname == "mofflott" {
        AsukaSpec {
            variant: AsukaVariant::Mofflott,
            m68k_clock_hz: 8_000_000,
            z80_clock_hz: 4_000_000,
            uses_ym2610: false,
            has_msm5205: true,
            has_cchip: false,
            has_sub_z180: false,
            pal_format: PaletteFormat::Xbgr555,
            scn_xoffs: 1,
            screen_height: 240,
            vis_y: 16,
            fixed_pri: false,
        }
    } else if shortname.starts_with("eto") {
        AsukaSpec {
            variant: AsukaVariant::Eto,
            m68k_clock_hz: 8_000_000,
            z80_clock_hz: 4_000_000,
            uses_ym2610: false,
            has_msm5205: false,
            has_cchip: false,
            has_sub_z180: false,
            pal_format: PaletteFormat::Xbgr555,
            scn_xoffs: 1,
            screen_height: 240,
            vis_y: 16,
            fixed_pri: true,
        }
    } else {
        AsukaSpec {
            variant: AsukaVariant::Asuka,
            m68k_clock_hz: 8_000_000,
            z80_clock_hz: 4_000_000,
            uses_ym2610: false,
            has_msm5205: true,
            has_cchip: false,
            has_sub_z180: false,
            pal_format: PaletteFormat::Xbgr555,
            scn_xoffs: 0,
            screen_height: 224,
            vis_y: 24,
            fixed_pri: false,
        }
    }
}

struct AsukaState {
    spec: AsukaSpec,
    main_rom: Vec<u8>,
    main_ram: Vec<u8>,
    scn: Tc0100Scn,
    oj: Pc090Oj,
    palette: Tc0110Pcr,
    syt: Tc0140Syt,
    ioc: Tc0220Ioc,
    cchip: CChipHle,
    /// The C-Chip EPROM of the set (`cchip:cchip_eprom`), read by our replacement of its program.
    cchip_eprom: Vec<u8>,

    // Cadash HD64180/Z180 sub-CPU shared memory & ROM.
    sub_rom: Vec<u8>,
    sub_shared: Vec<u8>,
    z180_io: [u8; 64],

    // Audio subsystem (YM2610 for bonzeadv; YM2151 + optional MSM5205 for others).
    z80_rom: Vec<u8>,
    z80_ram: Vec<u8>,
    z80_bank: u8,
    ym2610: Ym2610,
    ym2151: Ym2151,
    msm: Msm5205,
    adpcm_b: Vec<u8>,
    msm_rom: Vec<u8>,
    msm_pos: u32,
    msm_ff: bool,
    msm_active: bool,
    msm_sample_rem: u64,
    synth_cycle_rem: u64,
    last_z80_cycle: u64,
    render_audio: bool,
    stereo_buf: Vec<i16>,
    msm_buf: Vec<i16>,

    // Interrupt latches & inputs.
    irq4_pending: bool,
    irq5_pending: bool,
    z80_reset_requested: bool,
    syt_prev_nmi: bool,
    input: FrameInput,
    dsw_a: u8,
    dsw_b: u8,
}

impl AsukaState {
    fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let spec = spec_for(rom_set.desc.shortname);
        let mut main_rom = rom_set.require_region("maincpu")?.to_vec();
        // MAME init_earthjkr: fix documented bitrot at 0x7AAA (`0x357C` -> `0x317C`).
        if rom_set.desc.shortname == "earthjkr" && main_rom.len() > 0x7AAB {
            main_rom[0x7AAA] = 0x31;
            main_rom[0x7AAB] = 0x7C;
        }
        let scn_raw = rom_set.region("tc0100scn").unwrap_or(&[]);
        let oj_raw = rom_set.region("pc090oj").unwrap_or(&[]);
        let z80_rom = rom_set.region("audiocpu").unwrap_or(&[]).to_vec();
        let sub_rom = rom_set.region("subcpu").unwrap_or(&[]).to_vec();
        let adpcm_b = rom_set.region("ymsnd:adpcmb").unwrap_or(&[]).to_vec();
        let msm_rom = rom_set.region("msm").unwrap_or(&[]).to_vec();

        let mut scn = Tc0100Scn::new(decode_8x8_4bpp_packed_msb(scn_raw));
        scn.x_offset = spec.scn_xoffs;
        let mut oj = Pc090Oj::new(decode_16x16_4bpp_packed_msb(oj_raw), true);
        oj.x_offset = 0;
        oj.y_offset = 8;

        let mut msm = Msm5205::new();
        msm.set_bit_width(BitWidth::Bit4);

        let mut st = Self {
            spec,
            main_rom,
            main_ram: vec![0u8; 0x8000],
            scn,
            oj,
            palette: Tc0110Pcr::new(0, spec.pal_format),
            syt: Tc0140Syt::new(),
            ioc: Tc0220Ioc::new(),
            cchip: CChipHle::new(CChipGame::Bonzeadv),
            cchip_eprom: rom_set.region("cchip:cchip_eprom").unwrap_or(&[]).to_vec(),
            sub_rom,
            sub_shared: vec![0u8; 0x800],
            z180_io: [0u8; 64],
            z80_rom,
            z80_ram: vec![0u8; 0x2000],
            z80_bank: 0,
            ym2610: opnb(0.375),
            ym2151: Ym2151::new(),
            msm,
            adpcm_b,
            msm_rom,
            msm_pos: 0,
            msm_ff: false,
            msm_active: false,
            msm_sample_rem: 0,
            synth_cycle_rem: 0,
            last_z80_cycle: 0,
            render_audio: false,
            stereo_buf: Vec::with_capacity(2048),
            msm_buf: Vec::with_capacity(512),
            irq4_pending: false,
            irq5_pending: false,
            z80_reset_requested: false,
            syt_prev_nmi: false,
            input: FrameInput::default(),
            dsw_a: 0xFF,
            dsw_b: 0xFF,
        };
        st.apply_config(config);
        st.update_bonzeadv_cchip_inputs();
        Ok(st)
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.dsw_a = if config.dip_a != 0 { config.dip_a } else { 0xFF };
        self.dsw_b = if config.dip_b != 0 { config.dip_b } else { 0xFF };
        if config.free_play {
            self.dsw_a &= !0x30;
        }
    }

    fn reset(&mut self) {
        self.main_ram.fill(0);
        self.scn.reset();
        self.oj.reset();
        self.palette.reset();
        self.syt.reset();
        self.ioc.reset();
        self.cchip.reset();
        self.sub_shared.fill(0);
        self.z180_io = [0; 64];
        self.z80_ram.fill(0);
        self.z80_bank = 0;
        self.ym2610.reset();
        self.ym2151.reset();
        self.msm.reset();
        self.msm_pos = 0;
        self.msm_ff = false;
        self.msm_active = false;
        self.msm_sample_rem = 0;
        self.synth_cycle_rem = 0;
        self.last_z80_cycle = 0;
        self.stereo_buf.clear();
        self.msm_buf.clear();
        self.irq4_pending = false;
        self.irq5_pending = false;
        self.z80_reset_requested = false;
        self.syt_prev_nmi = false;
        self.update_bonzeadv_cchip_inputs();
    }

    fn update_bonzeadv_cchip_inputs(&mut self) {
        if !self.spec.has_cchip {
            return;
        }
        let p1 = self.input.pads[0];
        let p2 = self.input.pads[1];
        // 0x800007 (SRAM[3]): PA - START2=0x20, START1=0x40, SERVICE1=0x80 (active low).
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
        // 0x800009 (SRAM[4]): PB - COIN1=0x01, COIN2=0x02 (active HIGH!).
        let mut pb = 0xFCu8;
        if p1.has(ArcadePad::COIN) {
            pb |= 0x01;
        }
        if p2.has(ArcadePad::COIN) {
            pb |= 0x02;
        }
        // 0x80000B (SRAM[5]): PC - TILT=0x01, UP=0x04, DOWN=0x08, LEFT=0x10, RIGHT=0x20, B1=0x40, B2=0x80.
        let mut pc = 0xFFu8;
        if p1.has(ArcadePad::UP) {
            pc &= !0x04;
        }
        if p1.has(ArcadePad::DOWN) {
            pc &= !0x08;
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
        if p1.has(ArcadePad::BTN2) {
            pc &= !0x80;
        }
        // 0x80000D (SRAM[6]): AD - P2 cocktail controls (active low).
        let mut ad = 0xFFu8;
        if p2.has(ArcadePad::UP) {
            ad &= !0x02;
        }
        if p2.has(ArcadePad::DOWN) {
            ad &= !0x04;
        }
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
        self.cchip.asic_ram[1] = 0x01;
        self.cchip.sram[0x003] = pa;
        self.cchip.sram[0x004] = pb;
        self.cchip.sram[0x005] = pc;
        self.cchip.sram[0x006] = ad;
        if self.cchip.started() {
            cchip_prog::bonzeadv::frame(&mut self.cchip.sram, &self.cchip_eprom);
        }
    }

    fn player_byte(&self, player: usize) -> u8 {
        let p = self.input.pads[player];
        let mut v = 0xFFu8;
        if self.spec.variant == AsukaVariant::Cadash {
            // Cadash: bit 2=BTN2, bit 3=BTN1, high nibble RIGHT/LEFT/DOWN/UP.
            if p.has(ArcadePad::BTN2) {
                v &= !0x04;
            }
            if p.has(ArcadePad::BTN1) {
                v &= !0x08;
            }
            if p.has(ArcadePad::UP) {
                v &= !0x10;
            }
            if p.has(ArcadePad::DOWN) {
                v &= !0x20;
            }
            if p.has(ArcadePad::LEFT) {
                v &= !0x40;
            }
            if p.has(ArcadePad::RIGHT) {
                v &= !0x80;
            }
        } else {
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
        }
        v
    }

    fn coin_start_byte(&self) -> u8 {
        let p1 = self.input.pads[0];
        let p2 = self.input.pads[1];
        if self.spec.variant == AsukaVariant::Cadash {
            // Cadash IN2: 0x01=COIN1, 0x02=COIN2, 0x04=START2, 0x08=START1, 0x10=SERVICE1, 0x20=TILT.
            let mut v = 0xFFu8;
            if p1.has(ArcadePad::COIN) {
                v &= !0x01;
            }
            if p2.has(ArcadePad::COIN) {
                v &= !0x02;
            }
            if p2.has(ArcadePad::START) {
                v &= !0x04;
            }
            if p1.has(ArcadePad::START) {
                v &= !0x08;
            }
            if p1.has(ArcadePad::SERVICE) || p2.has(ArcadePad::SERVICE) {
                v &= !0x10;
            }
            v
        } else {
            // Asuka/Mofflott/Eto IN2: bits 4 & 5 are IP_ACTIVE_HIGH (must be 0 when idle).
            let mut v = 0xCFu8;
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
    }

    fn effective_dswa(&self) -> u8 {
        let mut d = self.dsw_a;
        if self.input.service_active || self.input.pads[0].has(ArcadePad::TEST) {
            d &= !0x04;
        }
        d
    }

    fn read_ioc(&self, offset: usize) -> u8 {
        self.ioc.read(
            offset,
            self.effective_dswa(),
            self.dsw_b,
            self.player_byte(0),
            self.player_byte(1),
            self.coin_start_byte(),
        )
    }

    #[inline]
    fn read_ram_word(&self, off: usize) -> u16 {
        let idx = off & 0x7FFE;
        u16::from_be_bytes([self.main_ram[idx], self.main_ram[idx + 1]])
    }

    #[inline]
    fn write_ram_word(&mut self, off: usize, data: u16, mask: u16) {
        let idx = off & 0x7FFE;
        if (mask & 0xFF00) != 0 {
            self.main_ram[idx] = (data >> 8) as u8;
        }
        if (mask & 0x00FF) != 0 {
            self.main_ram[idx + 1] = data as u8;
        }
    }

    fn read_syt(&mut self, byte_off: u32) -> u16 {
        if (byte_off & 2) != 0 { u16::from(self.syt.master_comm_r()) } else { 0xFFFF }
    }

    fn write_syt(&mut self, byte_off: u32, data: u16, mask: u16) {
        if (mask & 0x00FF) == 0 {
            return;
        }
        let b = (data & 0xFF) as u8;
        if (byte_off & 2) == 0 {
            self.syt.master_port_w(b);
        } else if self.syt.master_comm_w(b) {
            self.z80_reset_requested = true;
        }
    }

    fn read_m68k_word(&mut self, addr: u32) -> u16 {
        let a = addr & 0x00FF_FFFE;
        match self.spec.variant {
            AsukaVariant::Bonzeadv => match a {
                0x00_0000..=0x03_FFFE | 0x08_0000..=0x0F_FFFE => {
                    let i = (a as usize) % self.main_rom.len().max(2);
                    u16::from_be_bytes([self.main_rom[i], self.main_rom[i + 1]])
                }
                0x10_C000..=0x10_FFFE => self.read_ram_word((a - 0x10_C000) as usize),
                0x20_0000..=0x20_0006 => self.palette.word_r(((a - 0x20_0000) >> 1) as usize),
                0x39_0000 => u16::from(self.effective_dswa()),
                0x3B_0000 => u16::from(self.dsw_b),
                0x3D_0000 => 0xFFFF,
                0x3E_0000..=0x3E_0002 => self.read_syt(a - 0x3E_0000),
                0x80_0000..=0x80_07FE => {
                    u16::from(self.cchip.mem68_r(((a - 0x80_0000) >> 1) as usize))
                }
                0x80_0800..=0x80_0FFE => {
                    u16::from(self.cchip.asic_r(((a - 0x80_0800) >> 1) as usize))
                }
                0xC0_0000..=0xC0_FFFE => self.scn.ram_r(((a - 0xC0_0000) >> 1) as usize),
                0xC2_0000..=0xC2_000E => self.scn.ctrl_r(((a - 0xC2_0000) >> 1) as usize),
                0xD0_0000..=0xD0_3FFE => self.oj.word_r(((a - 0xD0_0000) >> 1) as usize),
                _ => 0xFFFF,
            },
            AsukaVariant::Asuka | AsukaVariant::Mofflott => match a {
                0x00_0000..=0x0F_FFFE => {
                    let i = (a as usize) % self.main_rom.len().max(2);
                    u16::from_be_bytes([self.main_rom[i], self.main_rom[i + 1]])
                }
                0x10_0000..=0x10_3FFE => self.read_ram_word((a - 0x10_0000) as usize),
                0x20_0000..=0x20_000E => self.palette.word_r(((a - 0x20_0000) >> 1) as usize),
                0x3E_0000..=0x3E_0002 => self.read_syt(a - 0x3E_0000),
                0x40_0000..=0x40_000E => u16::from(self.read_ioc(((a - 0x40_0000) >> 1) as usize)),
                0xC0_0000..=0xC0_FFFE => self.scn.ram_r(((a - 0xC0_0000) >> 1) as usize),
                0xC2_0000..=0xC2_000E => self.scn.ctrl_r(((a - 0xC2_0000) >> 1) as usize),
                0xD0_0000..=0xD0_3FFE => self.oj.word_r(((a - 0xD0_0000) >> 1) as usize),
                _ => 0xFFFF,
            },
            AsukaVariant::Cadash => match a {
                0x00_0000..=0x07_FFFE => {
                    let i = (a as usize) % self.main_rom.len().max(2);
                    u16::from_be_bytes([self.main_rom[i], self.main_rom[i + 1]])
                }
                0x0C_0000..=0x0C_0002 => self.read_syt(a - 0x0C_0000),
                0x10_0000..=0x10_7FFE => self.read_ram_word((a - 0x10_0000) as usize),
                0x80_0000..=0x80_0FFE => {
                    u16::from(self.sub_shared[((a - 0x80_0000) >> 1) as usize & 0x7FF])
                }
                0x90_0000..=0x90_000E => u16::from(self.read_ioc(((a - 0x90_0000) >> 1) as usize)),
                0xA0_0000..=0xA0_000E => self.palette.word_r(((a - 0xA0_0000) >> 1) as usize),
                0xB0_0000..=0xB0_3FFE => self.oj.word_r(((a - 0xB0_0000) >> 1) as usize),
                0xC0_0000..=0xC0_FFFE => self.scn.ram_r(((a - 0xC0_0000) >> 1) as usize),
                0xC2_0000..=0xC2_000E => self.scn.ctrl_r(((a - 0xC2_0000) >> 1) as usize),
                _ => 0xFFFF,
            },
            AsukaVariant::Eto => match a {
                0x00_0000..=0x0F_FFFE => {
                    let i = (a as usize) % self.main_rom.len().max(2);
                    u16::from_be_bytes([self.main_rom[i], self.main_rom[i + 1]])
                }
                0x10_0000..=0x10_000E => self.palette.word_r(((a - 0x10_0000) >> 1) as usize),
                0x20_0000..=0x20_3FFE => self.read_ram_word((a - 0x20_0000) as usize),
                0x30_0000..=0x30_000E => u16::from(self.read_ioc(((a - 0x30_0000) >> 1) as usize)),
                0x40_0000..=0x40_000E => u16::from(self.read_ioc(((a - 0x40_0000) >> 1) as usize)),
                0x4E_0000..=0x4E_0002 => self.read_syt(a - 0x4E_0000),
                0xC0_0000..=0xC0_3FFE => self.oj.word_r(((a - 0xC0_0000) >> 1) as usize),
                0xD0_0000..=0xD0_FFFE => self.scn.ram_r(((a - 0xD0_0000) >> 1) as usize),
                0xD2_0000..=0xD2_000E => self.scn.ctrl_r(((a - 0xD2_0000) >> 1) as usize),
                _ => 0xFFFF,
            },
        }
    }

    fn write_m68k_word(&mut self, addr: u32, data: u16, mask: u16) {
        let a = addr & 0x00FF_FFFE;
        match self.spec.variant {
            AsukaVariant::Bonzeadv => match a {
                0x10_C000..=0x10_FFFE => self.write_ram_word((a - 0x10_C000) as usize, data, mask),
                0x20_0000..=0x20_0006 => self.palette.word_w(((a - 0x20_0000) >> 1) as usize, data),
                0x3A_0000 => self.oj.sprite_ctrl = data,
                0x3E_0000..=0x3E_0002 => self.write_syt(a - 0x3E_0000, data, mask),
                0x80_0000..=0x80_07FE if (mask & 0x00FF) != 0 => {
                    let off = ((a - 0x80_0000) >> 1) as usize;
                    self.cchip.mem68_w(off, data as u8);
                    // The game reads the answer right after it asks.
                    if self.cchip.bank == 0 && matches!(off, 0x00E | 0x00F) && self.cchip.started()
                    {
                        cchip_prog::bonzeadv::frame(&mut self.cchip.sram, &self.cchip_eprom);
                    }
                }
                0x80_0800..=0x80_0FFE if (mask & 0x00FF) != 0 => {
                    let off = ((a - 0x80_0800) >> 1) as usize;
                    if off == 1 && data & 2 != 0 && !self.cchip.started() {
                        self.cchip.start();
                        cchip_prog::bonzeadv::boot(&mut self.cchip.sram);
                    }
                    self.cchip.asic68_w(off, data as u8);
                }
                0xC0_0000..=0xC0_FFFE => {
                    self.scn.ram_w(((a - 0xC0_0000) >> 1) as usize, data, mask)
                }
                0xC2_0000..=0xC2_000E => {
                    self.scn.ctrl_w(((a - 0xC2_0000) >> 1) as usize, data, mask);
                }
                0xD0_0000..=0xD0_3FFE => {
                    self.oj.word_w(((a - 0xD0_0000) >> 1) as usize, data, mask)
                }
                _ => {}
            },
            AsukaVariant::Asuka | AsukaVariant::Mofflott => match a {
                0x10_0000..=0x10_3FFE => self.write_ram_word((a - 0x10_0000) as usize, data, mask),
                0x20_0000..=0x20_000E => self.palette.word_w(((a - 0x20_0000) >> 1) as usize, data),
                0x3A_0000..=0x3A_0002 => self.oj.sprite_ctrl = data,
                0x3E_0000..=0x3E_0002 => self.write_syt(a - 0x3E_0000, data, mask),
                0x40_0000..=0x40_000E if (mask & 0x00FF) != 0 => {
                    self.ioc.write(((a - 0x40_0000) >> 1) as usize, data as u8);
                }
                0xC0_0000..=0xC0_FFFE => {
                    self.scn.ram_w(((a - 0xC0_0000) >> 1) as usize, data, mask)
                }
                0xC2_0000..=0xC2_000E => {
                    self.scn.ctrl_w(((a - 0xC2_0000) >> 1) as usize, data, mask);
                }
                0xD0_0000..=0xD0_3FFE => {
                    self.oj.word_w(((a - 0xD0_0000) >> 1) as usize, data, mask)
                }
                _ => {}
            },
            AsukaVariant::Cadash => match a {
                0x08_0000..=0x08_0002 => self.oj.sprite_ctrl = data,
                0x0C_0000..=0x0C_0002 => self.write_syt(a - 0x0C_0000, data, mask),
                0x10_0000..=0x10_7FFE => self.write_ram_word((a - 0x10_0000) as usize, data, mask),
                0x80_0000..=0x80_0FFE if (mask & 0x00FF) != 0 => {
                    self.sub_shared[((a - 0x80_0000) >> 1) as usize & 0x7FF] = data as u8;
                }
                0x90_0000..=0x90_000E if (mask & 0x00FF) != 0 => {
                    self.ioc.write(((a - 0x90_0000) >> 1) as usize, data as u8);
                }
                0xA0_0000..=0xA0_000E => self.palette.word_w(((a - 0xA0_0000) >> 1) as usize, data),
                0xB0_0000..=0xB0_3FFE => {
                    self.oj.word_w(((a - 0xB0_0000) >> 1) as usize, data, mask)
                }
                0xC0_0000..=0xC0_FFFE => {
                    self.scn.ram_w(((a - 0xC0_0000) >> 1) as usize, data, mask)
                }
                0xC2_0000..=0xC2_000E => {
                    self.scn.ctrl_w(((a - 0xC2_0000) >> 1) as usize, data, mask);
                }
                _ => {}
            },
            AsukaVariant::Eto => match a {
                0x10_0000..=0x10_000E => self.palette.word_w(((a - 0x10_0000) >> 1) as usize, data),
                0x20_0000..=0x20_3FFE => self.write_ram_word((a - 0x20_0000) as usize, data, mask),
                0x30_0000..=0x30_000E if (mask & 0x00FF) != 0 => {
                    self.ioc.write(((a - 0x30_0000) >> 1) as usize, data as u8);
                }
                0x4A_0000..=0x4A_0002 => self.oj.sprite_ctrl = data,
                0x4E_0000..=0x4E_0002 => self.write_syt(a - 0x4E_0000, data, mask),
                0xC0_0000..=0xC0_3FFE => {
                    self.oj.word_w(((a - 0xC0_0000) >> 1) as usize, data, mask)
                }
                0xC0_4000..=0xC0_FFFE => {
                    self.scn.ram_w(((a - 0xC0_0000) >> 1) as usize, data, mask)
                }
                0xD0_0000..=0xD0_FFFE => {
                    self.scn.ram_w(((a - 0xD0_0000) >> 1) as usize, data, mask)
                }
                0xD2_0000..=0xD2_000E => {
                    self.scn.ctrl_w(((a - 0xD2_0000) >> 1) as usize, data, mask);
                }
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

        let (synth_hz, cps): (u64, u64) =
            if self.spec.uses_ym2610 { (8_000_000, 144) } else { (4_000_000, 64) };
        let denom = self.spec.z80_clock_hz * cps;
        let total = u128::from(self.synth_cycle_rem) + u128::from(dz) * u128::from(synth_hz);
        let samples = (total / u128::from(denom)) as u32;
        self.synth_cycle_rem = (total % u128::from(denom)) as u64;

        if samples > 0 {
            if !self.render_audio {
                if self.spec.uses_ym2610 {
                    self.ym2610.step_timers_only(samples);
                } else {
                    self.ym2151.step_timers_only(samples);
                }
            } else {
                for _ in 0..samples {
                    let (l, r) = if self.spec.uses_ym2610 {
                        self.ym2610.step_sample(&[], &self.adpcm_b)
                    } else {
                        self.ym2151.step_sample()
                    };
                    self.stereo_buf.push(l);
                    self.stereo_buf.push(r);
                }
            }
        }

        if self.spec.has_msm5205 && !self.msm_rom.is_empty() {
            // 384 kHz / 48 = 8,000 Hz sample rate.
            let msm_total = u128::from(self.msm_sample_rem) + u128::from(dz) * 8_000u128;
            let msm_samples = (msm_total / u128::from(self.spec.z80_clock_hz)) as u32;
            self.msm_sample_rem = (msm_total % u128::from(self.spec.z80_clock_hz)) as u64;
            for _ in 0..msm_samples {
                let s = if self.msm_active {
                    let b = self.msm_rom[(self.msm_pos as usize) % self.msm_rom.len()];
                    let nib = if self.msm_ff { b & 0x0F } else { (b >> 4) & 0x0F };
                    self.msm_ff = !self.msm_ff;
                    if !self.msm_ff {
                        self.msm_pos = self.msm_pos.wrapping_add(1);
                    }
                    self.msm.write_data(nib);
                    self.msm.step_vck()
                } else {
                    0
                };
                if self.render_audio {
                    self.msm_buf.push(s);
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
            let banks = (self.z80_rom.len() / 0x4000).max(1);
            (usize::from(self.z80_bank) % banks) * 0x4000 + usize::from(addr & 0x3FFF)
        };
        self.z80_rom.get(idx % self.z80_rom.len()).copied().unwrap_or(0xFF)
    }

    fn z80_irq(&self) -> bool {
        if self.spec.uses_ym2610 { self.ym2610.irq() } else { self.ym2151.irq() }
    }
}

struct AsukaM68kBus<'a>(&'a mut AsukaState);

impl M68kBus for AsukaM68kBus<'_> {
    fn read_byte(&mut self, addr: u32, _at: u64) -> u8 {
        let w = self.0.read_m68k_word(addr & !1);
        if (addr & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
    }
    fn read_word(&mut self, addr: u32, _at: u64) -> u16 {
        self.0.read_m68k_word(addr)
    }
    fn write_byte(&mut self, addr: u32, val: u8, _at: u64) {
        if (addr & 1) == 0 {
            self.0.write_m68k_word(addr & !1, u16::from(val) << 8, 0xFF00);
        } else {
            self.0.write_m68k_word(addr & !1, u16::from(val), 0x00FF);
        }
    }
    fn write_word(&mut self, addr: u32, val: u16, _at: u64) {
        self.0.write_m68k_word(addr, val, 0xFFFF);
    }
    fn ipl(&mut self, _at: u64) -> u8 {
        if self.0.irq5_pending {
            5
        } else if self.0.irq4_pending {
            4
        } else {
            0
        }
    }
    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.0.irq4_pending || self.0.irq5_pending { at } else { u64::MAX }
    }
    fn acknowledge_interrupt(&mut self, level: u8, _at: u64) -> Option<u8> {
        if level == 5 {
            self.0.irq5_pending = false;
        } else if level == 4 {
            self.0.irq4_pending = false;
        }
        None
    }
}

struct AsukaZ80Bus<'a>(&'a mut AsukaState);

impl Z80Bus for AsukaZ80Bus<'_> {
    fn read(&mut self, address: u16, at: u64) -> u8 {
        if address < 0x8000 {
            return self.0.read_z80_rom(address);
        }
        if self.0.spec.uses_ym2610 {
            match address {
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
                _ => 0xFF,
            }
        } else {
            match address {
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
            }
        }
    }

    fn write(&mut self, address: u16, value: u8, at: u64) {
        if self.0.spec.uses_ym2610 {
            match address {
                0xC000..=0xDFFF => self.0.z80_ram[usize::from(address - 0xC000)] = value,
                0xE000..=0xE003 => {
                    self.0.catch_up_audio(at);
                    self.0.ym2610.write_port((address & 3) as u8, value);
                }
                0xE200 => self.0.syt.slave_port_w(value),
                0xE201 => self.0.syt.slave_comm_w(value),
                0xF200 => self.0.z80_bank = value & 0x03,
                _ => {}
            }
        } else {
            match address {
                0x8000..=0x8FFF => self.0.z80_ram[usize::from(address - 0x8000)] = value,
                0x9000..=0x9001 => {
                    self.0.catch_up_audio(at);
                    self.0.ym2151.write_port((address & 1) as u8, value);
                    self.0.z80_bank = self.0.ym2151.ct & 0x03;
                }
                0xA000 => self.0.syt.slave_port_w(value),
                0xA001 => self.0.syt.slave_comm_w(value),
                0xB000 if self.0.spec.has_msm5205 => {
                    self.0.msm_pos = (self.0.msm_pos & 0x00FF) | (u32::from(value) << 8);
                }
                0xC000 if self.0.spec.has_msm5205 => {
                    self.0.msm.reset();
                    self.0.msm_ff = false;
                    self.0.msm_active = true;
                }
                0xD000 if self.0.spec.has_msm5205 => {
                    self.0.msm.reset();
                    self.0.msm_active = false;
                    self.0.msm_pos &= 0xFF00;
                }
                0xE000 | 0xF000 => self.0.z80_bank = value & 0x03,
                _ => {}
            }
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

struct CadashSubBus<'a>(&'a mut AsukaState);

impl Z80Bus for CadashSubBus<'_> {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        match address {
            0x0000..=0x7FFF => self.0.sub_rom.get(usize::from(address)).copied().unwrap_or(0xFF),
            0x8000..=0x87FF => self.0.sub_shared[usize::from(address - 0x8000)],
            _ => 0xFF,
        }
    }
    fn write(&mut self, address: u16, value: u8, _at: u64) {
        if (0x8000..=0x87FF).contains(&address) {
            self.0.sub_shared[usize::from(address - 0x8000)] = value;
        }
    }
    fn input(&mut self, port: u16, _at: u64) -> u8 {
        let p = (port & 0xFF) as usize;
        if p < 64 { self.0.z180_io[p] } else { 0xFF }
    }
    fn output(&mut self, port: u16, value: u8, _at: u64) -> u32 {
        let p = (port & 0xFF) as usize;
        if p < 64 {
            self.0.z180_io[p] = value;
        }
        0
    }
    fn int(&mut self, _at: u64) -> bool {
        false
    }
}

/// Complete Taito Asuka arcade board driver.
pub struct AsukaBoard {
    desc: &'static RomSetDesc,
    state: AsukaState,
    m68k: M68kCpu,
    z80: Z80Cpu,
    sub_z180: Z80Cpu,
    indexed: Vec<u16>,
    pri_buf: Vec<u8>,
    fb: Framebuffer,
    mixer: AudioMixer,
    audio_sample_rem: u64,
    cpu_speed_percent: u32,
}

impl AsukaBoard {
    /// Creates a new Taito Asuka board instance from `rom_set` and `config`.
    ///
    /// # Errors
    /// Returns an error if required ROM regions are missing.
    pub fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let state = AsukaState::new(rom_set, config)?;
        let h = state.spec.screen_height;
        let mut board = Self {
            desc: rom_set.desc,
            state,
            m68k: M68kCpu::new(),
            z80: crate::z80::power_on(),
            sub_z180: Z80Cpu::new_z180(),
            indexed: vec![0u16; SCREEN_WIDTH * h],
            pri_buf: vec![0u8; SCREEN_WIDTH * h],
            fb: Framebuffer::new(SCREEN_WIDTH as u32, h as u32),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            audio_sample_rem: 0,
            cpu_speed_percent: config.cpu_speed_percent.clamp(25, 400),
        };
        board.reset();
        Ok(board)
    }

    fn render_video(&mut self) {
        let h = self.state.spec.screen_height;
        let vis_y = self.state.spec.vis_y;
        self.indexed.fill(0);
        self.pri_buf.fill(0);

        let l0 = self.state.scn.bottom_layer();
        let l1 = l0 ^ 1;
        self.state.scn.draw_layer(
            &mut self.indexed,
            &mut self.pri_buf,
            SCREEN_WIDTH,
            h,
            0,
            vis_y,
            l0,
            true,
            1,
            0,
        );
        self.state.scn.draw_layer(
            &mut self.indexed,
            &mut self.pri_buf,
            SCREEN_WIDTH,
            h,
            0,
            vis_y,
            l1,
            false,
            2,
            0xFF,
        );
        self.state.scn.draw_layer(
            &mut self.indexed,
            &mut self.pri_buf,
            SCREEN_WIDTH,
            h,
            0,
            vis_y,
            2,
            false,
            4,
            0xFF,
        );

        let sctrl = self.state.oj.sprite_ctrl;
        let colbank = (sctrl & 0x3C) << 2;
        let pri_mask = if !self.state.spec.fixed_pri && (sctrl & 1) != 0 { 0x06 } else { 0x04 };
        self.state.oj.draw_sprites(
            &mut self.indexed,
            &mut self.pri_buf,
            SCREEN_WIDTH,
            h,
            0,
            vis_y,
            colbank,
            pri_mask,
        );

        blit_indexed_to_fb(&self.indexed, &self.state.palette, &mut self.fb);
    }
}

impl ArcadeDriver for AsukaBoard {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        let extra = if self.state.spec.has_cchip {
            " + C-Chip HLE + YM2610"
        } else if self.state.spec.has_sub_z180 {
            " + Z180 Sub-CPU + YM2151"
        } else if self.state.spec.has_msm5205 {
            " + YM2151 + MSM5205"
        } else {
            " + YM2151"
        };
        format!(
            "Taito Asuka (68000 {} MHz + TC0100SCN + PC090OJ{extra})",
            self.state.spec.m68k_clock_hz / 1_000_000
        )
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.state.input = *input;
        self.state.render_audio = render_audio;
        self.state.stereo_buf.clear();
        self.state.msm_buf.clear();

        let m68k_per_frame =
            (self.state.spec.m68k_clock_hz * u64::from(self.cpu_speed_percent)) / (60 * 100);
        let z80_per_frame = self.state.spec.z80_clock_hz / 60;
        let sub_per_frame = 8_000_000u64 / 60;
        let has_z80 = !self.state.z80_rom.is_empty();
        let has_sub = self.state.spec.has_sub_z180 && !self.state.sub_rom.is_empty();

        let m_start = self.m68k.cycles();
        let mut z_acc = 0u64;
        let s_start = self.sub_z180.cycles();

        for line in 0..SCANLINES_PER_FRAME {
            if line == VBLANK_LINE {
                self.state.oj.eof_callback();
                if render_video {
                    self.render_video();
                }
                if self.state.spec.has_cchip {
                    self.state.update_bonzeadv_cchip_inputs();
                    self.state.irq4_pending = true;
                } else if self.state.spec.variant == AsukaVariant::Cadash {
                    self.state.irq4_pending = true;
                } else {
                    self.state.irq5_pending = true;
                }
                self.m68k.invalidate_irq_cache();
            } else if line == VBLANK_LINE + 1 && self.state.spec.variant == AsukaVariant::Cadash {
                self.state.irq5_pending = true;
                self.m68k.invalidate_irq_cache();
            }

            let m_target =
                m_start + (m68k_per_frame * u64::from(line + 1)) / u64::from(SCANLINES_PER_FRAME);
            if self.m68k.cycles() < m_target {
                let mut bus = AsukaM68kBus(&mut self.state);
                self.m68k.run(&mut bus, m_target);
            }

            if has_sub {
                let s_target = s_start
                    + (sub_per_frame * u64::from(line + 1)) / u64::from(SCANLINES_PER_FRAME);
                if self.sub_z180.cycles() < s_target {
                    let mut sbus = CadashSubBus(&mut self.state);
                    self.sub_z180.run(&mut sbus, s_target);
                }
            }

            if self.state.z80_reset_requested {
                self.state.z80_reset_requested = false;
                self.z80.reset();
                self.state.z80_bank = 0;
                self.state.last_z80_cycle = 0;
                self.state.synth_cycle_rem = 0;
                self.state.syt_prev_nmi = false;
                self.state.msm_sample_rem = 0;
            }

            let next_z_acc = (z80_per_frame * u64::from(line + 1)) / u64::from(SCANLINES_PER_FRAME);
            let z_slice = next_z_acc - z_acc;
            z_acc = next_z_acc;
            if has_z80 && !self.state.syt.sound_reset && z_slice > 0 {
                let z_target = self.z80.cycles() + z_slice;
                let mut zbus = AsukaZ80Bus(&mut self.state);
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
            let gain = match (self.state.spec.uses_ym2610, self.state.spec.has_msm5205) {
                (true, _) => 256,
                (_, true) => route(0.25, YM2151),
                _ => route(0.50, YM2151),
            };
            self.mixer.mix_resampled_sum(&self.state.stereo_buf, gain);
            if !self.state.msm_buf.is_empty() {
                self.mixer.mix_resampled_mono(&self.state.msm_buf, route(0.50, MSM5205));
            }
            let _ = self.mixer.finish_frame(false);
        }
    }

    fn reset(&mut self) {
        self.state.reset();
        self.m68k = M68kCpu::new();
        {
            let mut bus = AsukaM68kBus(&mut self.state);
            self.m68k.reset(&mut bus);
        }
        self.m68k.set_cycles(0);
        self.z80 = crate::z80::power_on();
        self.z80.reset();
        self.sub_z180 = Z80Cpu::new_z180();
        self.sub_z180.reset();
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
        io.section(*b"ASUK", 1, |io, _| {
            self.m68k.state(io);
            self.z80.state(io);
            self.sub_z180.state(io);
            io.bytes(&mut self.state.main_ram);
            self.state.scn.state(io);
            self.state.oj.state(io);
            self.state.palette.state(io);
            self.state.syt.state(io);
            self.state.ioc.state(io);
            self.state.cchip.state(io);
            io.bytes(&mut self.state.sub_shared);
            io.bytes(&mut self.state.z180_io);
            io.bytes(&mut self.state.z80_ram);
            self.state.z80_bank.state(io);
            self.state.ym2610.state(io);
            self.state.ym2151.state(io);
            self.state.msm.state(io);
            self.state.msm_pos.state(io);
            self.state.msm_ff.state(io);
            self.state.msm_active.state(io);
            self.state.msm_sample_rem.state(io);
            self.state.synth_cycle_rem.state(io);
            self.state.last_z80_cycle.state(io);
            self.state.irq4_pending.state(io);
            self.state.irq5_pending.state(io);
            self.state.z80_reset_requested.state(io);
            self.state.syt_prev_nmi.state(io);
            self.audio_sample_rem.state(io);
            self.mixer.state(io);
        });
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.state.main_ram)
    }
}

/// Registry constructor for [`AsukaBoard`].
///
/// # Errors
/// Returns an error if required ROM regions cannot be loaded.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(AsukaBoard::new(rom_set, config)?))
}
