//! Midway Wolf-Unit (`midwunit`) arcade board driver.
//!
//! Supported games (6 parents + 19 clones = 25 sets):
//! - Mortal Kombat 3, Ultimate Mortal Kombat 3
//! - WWF: Wrestlemania
//! - NHL Open Ice: 2 on 2 Challenge
//! - NBA Hangtime, NBA Maximum Hangtime
//! - Rampage: World Tour
//!
//! Hardware summary (audited MAME `mame0289`: `src/mame/williams/midwunit.cpp`,
//! `src/mame/williams/midwunit_m.cpp`, `src/mame/williams/midtunit_v.cpp`,
//! `src/mame/williams/midwayic.cpp`, `src/mame/shared/dcs.cpp`, all `BSD-3-Clause`):
//! - Main CPU: TI TMS34010 @ 50 MHz (`6.25 MHz` state cycles), `INT1` = DMA2 done.
//! - Video: Midway Wolf-Unit DMA2 blitter + 1 MiB VRAM + 32768-entry xRGB555 palette,
//!   `400 x 254` visible @ `54.7068 Hz`.
//! - Sound: Midway DCS (`Dcs8k`, ADSP-2105 @ 10 MHz with 8 KiW external SRAM).
//! - Security: Microchip PIC16C57 (`MidwaySerialPic`, emulated when PIC ROM is present for UMK3,
//!   NBA Hangtime/Maximum Hangtime, and Rampage World Tour; deterministic serial-shift simulator
//!   for MK3, WWF Wrestlemania, and Open Ice).
//! - NVRAM: 48 KiB battery-backed CMOS RAM (`0x0140_0000..=0x0145_FFFF`) gated by `cmos_enable_w`.

#![forbid(unsafe_code)]

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_state::{StateIo, Stateful, state_enum};
use forge_tms34010::{Bus as TmsBus, Tms34010};

use super::dcs::{DCS_CLOCK_HZ, DcsBoard, DcsVariant};
use super::dma2::{
    Dma2Variant, MidwayDma2, tms_begin_scanline, tms_display_params, tms_end_scanline,
};
use super::midway_pic::{MidwaySerialPic, PicWiring};
pub use super::midwunit_manifest::{DRIVER_ID, FAMILY_NAME, ROM_SETS};
use super::midwunit_manifest::{REFRESH_HZ, SCREEN_H, SCREEN_W};
use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput, VideoFrame};

const VIS_MIN_X: usize = 101;
const VIS_MIN_Y: u16 = 20;
const VIS_MAX_Y: u16 = 274;
const TOTAL_LINES: u16 = 289;

const TMS_CLOCK_HZ: u32 = 50_000_000;
const TMS_STATE_HZ: u32 = TMS_CLOCK_HZ / 8; // TMS34010 divides master clock by 8
const TMS_CYCLES_PER_LINE: u32 = ((TMS_STATE_HZ as f64) / (REFRESH_HZ * TOTAL_LINES as f64)) as u32;
const DCS_CYCLES_PER_LINE: u32 = ((DCS_CLOCK_HZ as f64) / (REFRESH_HZ * TOTAL_LINES as f64)) as u32;
const PIC_CLOCK_HZ: u64 = 4_000_000 / 4; // 4 MHz PIC16C57 Fosc / 4
const PIC_CYCLES_PER_LINE: u64 = ((PIC_CLOCK_HZ as f64) / (REFRESH_HZ * TOTAL_LINES as f64)) as u64;

const DRAM_WORDS: usize = 0x4_0000; // 512 KiB (0x0100_0000..=0x013F_FFFF bits)
const CMOS_BYTES: usize = 0xC000; // 48 KiB (0x0140_0000..=0x0145_FFFF bits)

/// Per-game Wolf-Unit hardware quirk and input layout selector.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum WunitVariant {
    Mk3,
    Umk3,
    WwfMania,
    OpenIce,
    NbaHangtime,
    RampageWt,
}

state_enum!(WunitVariant { Mk3, Umk3, WwfMania, OpenIce, NbaHangtime, RampageWt });

impl WunitVariant {
    fn from_shortname(name: &str) -> Self {
        if name.starts_with("umk3") {
            Self::Umk3
        } else if name.starts_with("wwfmania") {
            Self::WwfMania
        } else if name.starts_with("openice") {
            Self::OpenIce
        } else if name.starts_with("nbahangt") || name.starts_with("nbamht") {
            Self::NbaHangtime
        } else if name.starts_with("rmpgwt") {
            Self::RampageWt
        } else {
            Self::Mk3
        }
    }

    /// Default DIP switch word (`m_ports[2]` = `DSW`) matching MAME defaults.
    const fn default_dsw(self) -> u16 {
        match self {
            Self::Mk3 | Self::Umk3 => 0xD47D,
            Self::WwfMania => 0x7F49,
            Self::OpenIce => 0x8B3E,
            Self::NbaHangtime => 0x7F41,
            Self::RampageWt => 0x813E,
        }
    }

    const fn default_year(self) -> u32 {
        match self {
            Self::Mk3 | Self::Umk3 | Self::WwfMania | Self::OpenIce => 1995,
            Self::NbaHangtime => 1996,
            Self::RampageWt => 1997,
        }
    }
}

/// Wolf-Unit board state split from the TMS34010 CPU for clean bus borrows.
struct WunitHw {
    variant: WunitVariant,
    rom: Vec<u16>,
    gfxrom: Vec<u8>,
    dram: Vec<u16>,
    cmos: Vec<u8>,
    cmos_write_enable: bool,
    iodata: [u16; 8],
    ioshuffle: [u8; 16],
    video: MidwayDma2,
    dcs: DcsBoard,
    pic: MidwaySerialPic,
    /// Latched input words: `[IN0, IN1, DSW, IN2]`.
    ports: [u16; 4],
    /// Accumulated cycle penalty from UMK3 palette circular-buffer throttle.
    penalty_cycles: u32,
    dma_irq_dirty: bool,
    /// Remaining DCS cycles available in the current scanline for inline host-write catchup.
    dcs_line_rem: u32,
    /// Whether the current frame is collecting audio samples.
    dcs_collect_audio: bool,
}

impl WunitHw {
    fn new(
        variant: WunitVariant,
        main_rom: &[u8],
        dcs_rom: Vec<u8>,
        video_rom: Vec<u8>,
        pic_rom: Option<&[u8]>,
    ) -> Self {
        let mut rom = vec![0xFFFFu16; 0x8_0000];
        for (dst, &[lo, hi]) in rom.iter_mut().zip(main_rom.as_chunks::<2>().0) {
            *dst = u16::from_le_bytes([lo, hi]);
        }

        let pic = match pic_rom {
            Some(bytes) if bytes.iter().any(|&b| b != 0) => {
                MidwaySerialPic::new_emulated(bytes, PicWiring::WolfUnit)
            }
            _ => MidwaySerialPic::new_serial_sim(528, variant.default_year()),
        };

        let mut ioshuffle = [0u8; 16];
        for (i, slot) in ioshuffle.iter_mut().enumerate() {
            *slot = (i % 8) as u8;
        }

        Self {
            variant,
            rom,
            gfxrom: video_rom,
            dram: vec![0u16; DRAM_WORDS],
            cmos: vec![0u8; CMOS_BYTES],
            cmos_write_enable: false,
            iodata: [0; 8],
            ioshuffle,
            video: MidwayDma2::new(Dma2Variant::WUnit, true, TMS_STATE_HZ),
            dcs: DcsBoard::new(DcsVariant::Dcs8k, dcs_rom),
            pic,
            ports: [0xFFFF, 0xFFFF, variant.default_dsw(), 0xFFFF],
            penalty_cycles: 0,
            dma_irq_dirty: false,
            dcs_line_rem: 0,
            dcs_collect_audio: false,
        }
    }

    fn reset(&mut self) {
        self.dram.fill(0);
        self.cmos_write_enable = false;
        self.iodata = [0; 8];
        for (i, slot) in self.ioshuffle.iter_mut().enumerate() {
            *slot = (i % 8) as u8;
        }
        self.video.reset();
        self.dcs.reset_w(false);
        self.dcs.reset_w(true);
        self.pic.reset();
        self.penalty_cycles = 0;
        self.dma_irq_dirty = false;
    }

    fn wwfmania_io_shuffle(&mut self, data: u16) {
        for (i, slot) in self.ioshuffle.iter_mut().enumerate() {
            *slot = (i % 8) as u8;
        }
        match data {
            1 => {
                self.ioshuffle[4] = 0;
                self.ioshuffle[8] = 1;
                self.ioshuffle[1] = 2;
                self.ioshuffle[9] = 3;
                self.ioshuffle[2] = 4;
            }
            2 => {
                self.ioshuffle[8] = 0;
                self.ioshuffle[2] = 1;
                self.ioshuffle[4] = 2;
                self.ioshuffle[6] = 3;
                self.ioshuffle[1] = 4;
            }
            3 => {
                self.ioshuffle[1] = 0;
                self.ioshuffle[8] = 1;
                self.ioshuffle[2] = 2;
                self.ioshuffle[10] = 3;
                self.ioshuffle[5] = 4;
            }
            4 => {
                self.ioshuffle[2] = 0;
                self.ioshuffle[4] = 1;
                self.ioshuffle[1] = 2;
                self.ioshuffle[7] = 3;
                self.ioshuffle[8] = 4;
            }
            _ => {}
        }
    }

    #[inline]
    fn io_r(&mut self, word_off: usize) -> u16 {
        let slot = self.ioshuffle[word_off & 0x0F];
        match slot {
            0..=3 => self.ports[usize::from(slot)],
            4 => (u16::from(self.pic.status_r()) << 12) | self.dcs.control_r(),
            _ => 0xFFFF,
        }
    }

    #[inline]
    fn io_w(&mut self, word_off: usize, val: u16) {
        let slot = usize::from(self.ioshuffle[word_off & 0x0F] & 7);
        if slot == 1 {
            // Bit 4 resets DCS sound CPU (`~newword & 0x10`).
            self.dcs.reset_w((!val & 0x0010) != 0);
            // Bit 5 (active low) resets security PIC.
            self.pic.reset_line_w((val & 0x0020) != 0);
        }
        self.iodata[slot] = val;
    }

    #[inline]
    fn read_cmos(&self, word_idx: usize) -> u16 {
        let off = word_idx * 2;
        if off + 1 < self.cmos.len() {
            u16::from_le_bytes([self.cmos[off], self.cmos[off + 1]])
        } else {
            0
        }
    }

    #[inline]
    fn write_cmos(&mut self, word_idx: usize, val: u16) {
        let off = word_idx * 2;
        if off + 1 < self.cmos.len() {
            let bytes = val.to_le_bytes();
            self.cmos[off] = bytes[0];
            self.cmos[off + 1] = bytes[1];
        }
    }
    #[cold]
    #[inline(never)]
    fn read_u16_slow(&mut self, a: u32) -> u16 {
        match a {
            0x0140_0000..=0x0145_FFF0 => self.read_cmos(((a - 0x0140_0000) >> 4) as usize),
            0x0160_0000..=0x0160_0010 => u16::from(self.pic.read()),
            0x0168_0000..=0x0168_0010 => self.dcs.data_r() & 0x00FF,
            0x0180_0000..=0x0187_FFF0 => self.io_r(((a - 0x0180_0000) >> 4) as usize),
            0x0188_0000..=0x018F_FFF0 => self.video.read_palette(((a - 0x0188_0000) >> 4) as usize),
            0x01A0_0000..=0x01A0_00F0 | 0x01A8_0000..=0x01A8_00F0 => {
                self.video.read_dma(((a >> 4) & 0x0F) as usize)
            }
            0x01B0_0000..=0x01B0_0010 => self.video.read_control(),
            0x0200_0000..=0x06FF_FFF0 => {
                self.video.read_gfxrom(&self.gfxrom, ((a - 0x0200_0000) >> 4) as usize)
            }
            _ => 0xFFFF,
        }
    }

    #[cold]
    #[inline(never)]
    fn write_u16_slow(&mut self, a: u32, val: u16) {
        match a {
            0x0140_0000..=0x0145_FFF0 => {
                if self.cmos_write_enable {
                    self.write_cmos(((a - 0x0140_0000) >> 4) as usize, val);
                    self.cmos_write_enable = false;
                }
            }
            0x0148_0000..=0x014F_FFF0 => {
                self.cmos_write_enable = true;
            }
            0x0160_0000..=0x0160_0010 => {
                if a == 0x0160_0000 {
                    self.pic.write((val & 0x00FF) as u8);
                }
            }
            0x0168_0000..=0x0168_0010 => {
                if a == 0x0168_0000 {
                    if self.dcs.is_input_full() && self.dcs_line_rem > 0 {
                        let used = self.dcs.run_until_input_acked(
                            self.dcs_line_rem.min(128),
                            self.dcs_collect_audio,
                        );
                        self.dcs_line_rem -= used;
                    }
                    self.dcs.data_w(val & 0x00FF);
                }
            }
            0x0180_0000..=0x0187_FFF0 => {
                if self.variant == WunitVariant::WwfMania && a == 0x0180_0000 {
                    self.wwfmania_io_shuffle(val);
                } else {
                    self.io_w(((a - 0x0180_0000) >> 4) as usize, val);
                }
            }
            0x0188_0000..=0x018F_FFF0 => {
                self.video.write_palette(((a - 0x0188_0000) >> 4) as usize, val);
            }
            0x01A0_0000..=0x01A0_00F0 | 0x01A8_0000..=0x01A8_00F0 => {
                if self.video.write_dma(((a >> 4) & 0x0F) as usize, val, &self.gfxrom) {
                    self.dma_irq_dirty = true;
                }
            }
            0x01B0_0000..=0x01B0_0010 => {
                self.video.write_control(val);
            }
            _ => {}
        }
    }
}

impl TmsBus for WunitHw {
    #[inline(always)]
    fn read_u16(&mut self, bit_addr: u32) -> u16 {
        let a = bit_addr & !0xF;
        if a >= 0xFF80_0000 {
            return self.rom[((a - 0xFF80_0000) >> 4) as usize];
        }
        if (0x0100_0000..=0x013F_FFF0).contains(&a) {
            return self.dram[((a - 0x0100_0000) >> 4) as usize & (DRAM_WORDS - 1)];
        }
        if a <= 0x003F_FFF0 {
            return self.video.read_vram(((a >> 4) & 0x3_FFFF) as usize);
        }
        self.read_u16_slow(a)
    }

    #[inline(always)]
    fn write_u16(&mut self, bit_addr: u32, val: u16) {
        let a = bit_addr & !0xF;
        if (0x0100_0000..=0x013F_FFF0).contains(&a) {
            let idx = ((a - 0x0100_0000) >> 4) as usize & (DRAM_WORDS - 1);
            self.dram[idx] = val;
            if self.variant == WunitVariant::Umk3 && (0x0106_A060..=0x0106_A090).contains(&a) {
                self.penalty_cycles = self.penalty_cycles.saturating_add(100);
            }
            return;
        }
        if a <= 0x003F_FFF0 {
            self.video.write_vram(((a >> 4) & 0x3_FFFF) as usize, val);
            return;
        }
        self.write_u16_slow(a, val);
    }

    #[inline]
    fn shiftreg_read(&mut self, addr: u32) -> bool {
        if addr < 0x0040_0000 {
            self.video.to_shiftreg(addr);
            true
        } else {
            false
        }
    }

    #[inline]
    fn shiftreg_write(&mut self, addr: u32) -> bool {
        if addr < 0x0040_0000 {
            self.video.from_shiftreg(addr);
            true
        } else {
            false
        }
    }
}

#[inline]
fn pack_player_byte(mut port: u16, shift: u32, pad: ArcadePad, btns: [u16; 3]) -> u16 {
    if pad.has(ArcadePad::UP) {
        port &= !(0x01 << shift);
    }
    if pad.has(ArcadePad::DOWN) {
        port &= !(0x02 << shift);
    }
    if pad.has(ArcadePad::LEFT) {
        port &= !(0x04 << shift);
    }
    if pad.has(ArcadePad::RIGHT) {
        port &= !(0x08 << shift);
    }
    if pad.has(btns[0]) {
        port &= !(0x10 << shift);
    }
    if pad.has(btns[1]) {
        port &= !(0x20 << shift);
    }
    if pad.has(btns[2]) {
        port &= !(0x40 << shift);
    }
    port
}

/// Midway Wolf-Unit arcade board driver instance.
pub struct MidWUnitDriver {
    rom_set: &'static RomSetDesc,
    cpu: Tms34010,
    hw: WunitHw,
    fb: Framebuffer,
    mixer: AudioMixer,
    config: DriverConfig,
    audio_phase: f64,
}

/// Factory function for creating a [`MidWUnitDriver`] instance.
///
/// # Errors
/// Returns an error if the required `"maincpu"` ROM region is missing.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    let main_rom = rom_set
        .region("maincpu")
        .ok_or_else(|| "midwunit: missing 'maincpu' ROM region".to_string())?;
    let dcs_rom = rom_set.region("dcs").map(ToOwned::to_owned).unwrap_or_default();
    let video_rom = rom_set.region("video").map(ToOwned::to_owned).unwrap_or_default();
    let pic_rom = rom_set.region("pic");

    let variant = WunitVariant::from_shortname(rom_set.desc.shortname);
    let mut drv = MidWUnitDriver {
        rom_set: rom_set.desc,
        cpu: Tms34010::new(),
        hw: WunitHw::new(variant, main_rom, dcs_rom, video_rom, pic_rom),
        fb: Framebuffer::new(SCREEN_W, SCREEN_H),
        mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
        config: *config,
        audio_phase: 0.0,
    };
    drv.reset();
    Ok(Box::new(drv))
}

impl MidWUnitDriver {
    fn update_inputs(&mut self, input: &FrameInput) {
        let p1 = input.pads[0];
        let p2 = input.pads[1];
        let p3 = input.pads[2];
        let p4 = input.pads[3];

        let mut dsw = self.hw.variant.default_dsw();
        // Configure 4-player cabinet DIP bit automatically when P3/P4 are active, or default 4P.
        if self.hw.variant == WunitVariant::OpenIce {
            dsw |= 0x1000;
        } else if self.hw.variant == WunitVariant::NbaHangtime {
            dsw |= 0x0080;
        }

        let mut in0 = 0xFFFFu16;
        let mut in1 = 0xFFFFu16;
        let mut in2 = 0xFFFFu16;

        if p1.has(ArcadePad::COIN) {
            in2 &= !0x0001;
        }
        if p2.has(ArcadePad::COIN) {
            in2 &= !0x0002;
        }
        if p1.has(ArcadePad::START) {
            in2 &= !0x0004;
        }
        if input.service_active || p1.has(ArcadePad::TEST) {
            in2 &= !0x0010;
        }
        if p2.has(ArcadePad::START) {
            in2 &= !0x0020;
        }
        if p1.has(ArcadePad::SERVICE) {
            in2 &= !0x0040;
        }
        if p3.has(ArcadePad::COIN) {
            in2 &= !0x0080;
        }
        if p4.has(ArcadePad::COIN) {
            in2 &= !0x0100;
        }

        match self.hw.variant {
            WunitVariant::Mk3 | WunitVariant::Umk3 => {
                // 6-button fighting layout: HP, Block, HK, LP, LK, Run.
                let b123 = [ArcadePad::BTN1, ArcadePad::BTN2, ArcadePad::BTN3];
                in0 = pack_player_byte(in0, 0, p1, b123);
                in0 = pack_player_byte(in0, 8, p2, b123);
                if p1.has(ArcadePad::BTN4) {
                    in1 &= !0x0001;
                }
                if p1.has(ArcadePad::BTN5) {
                    in1 &= !0x0002;
                }
                if p1.has(ArcadePad::BTN6) {
                    in1 &= !0x0004;
                }
                if p2.has(ArcadePad::BTN4) {
                    in1 &= !0x0010;
                }
                if p2.has(ArcadePad::BTN5) {
                    in1 &= !0x0020;
                }
                if p2.has(ArcadePad::BTN6) {
                    in1 &= !0x0040;
                }
            }
            WunitVariant::WwfMania => {
                // 5-button wrestling layout: Punch, Defense, Power Punch, Kick, Power Kick.
                let b123 = [ArcadePad::BTN1, ArcadePad::BTN2, ArcadePad::BTN3];
                in0 = pack_player_byte(in0, 0, p1, b123);
                in0 = pack_player_byte(in0, 8, p2, b123);
                if p1.has(ArcadePad::BTN4) {
                    in1 &= !0x0001;
                }
                if p1.has(ArcadePad::BTN5) {
                    in1 &= !0x0002;
                }
                if p2.has(ArcadePad::BTN4) {
                    in1 &= !0x0010;
                }
                if p2.has(ArcadePad::BTN5) {
                    in1 &= !0x0020;
                }
            }
            WunitVariant::OpenIce | WunitVariant::NbaHangtime => {
                // 4-player sports: Shoot/Block (BTN2), Pass/Steal (BTN3), Turbo (BTN1).
                let sports = [ArcadePad::BTN2, ArcadePad::BTN3, ArcadePad::BTN1];
                in0 = pack_player_byte(in0, 0, p1, sports);
                in0 = pack_player_byte(in0, 8, p2, sports);
                in1 = pack_player_byte(in1, 0, p3, sports);
                in1 = pack_player_byte(in1, 8, p4, sports);
                if p3.has(ArcadePad::START) {
                    in2 &= !0x0200;
                }
                if p4.has(ArcadePad::START) {
                    in2 &= !0x0400;
                }
            }
            WunitVariant::RampageWt => {
                // 3-player Rampage: Punch (BTN2), Kick (BTN3), Jump (BTN1).
                let rmpg = [ArcadePad::BTN2, ArcadePad::BTN3, ArcadePad::BTN1];
                in0 = pack_player_byte(in0, 0, p1, rmpg);
                in0 = pack_player_byte(in0, 8, p2, rmpg);
                in1 = pack_player_byte(in1, 0, p3, rmpg);
                if p3.has(ArcadePad::START) {
                    in2 &= !0x0200;
                }
            }
        }

        self.hw.ports = [in0, in1, dsw, in2];
    }
}

impl ArcadeDriver for MidWUnitDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.rom_set
    }

    fn hardware_summary(&self) -> String {
        "Midway Wolf-Unit: TMS34010 @ 50 MHz, DMA2, DCS 8K ADSP-2105, PIC16C57".to_string()
    }

    fn reset(&mut self) {
        self.hw.reset();
        self.cpu.reset(&mut self.hw);
        self.fb.clear([0, 0, 0, 0xFF]);
        self.mixer.reset();
        self.audio_phase = 0.0;
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.update_inputs(input);

        let speed_pct = self.config.cpu_speed_percent.clamp(25, 400);
        let tms_per_line = (u64::from(TMS_CYCLES_PER_LINE) * u64::from(speed_pct) / 100) as u32;

        let exact_samples = f64::from(self.mixer.sample_rate()) / REFRESH_HZ + self.audio_phase;
        let stereo_frames = exact_samples.floor() as usize;
        self.audio_phase = exact_samples - (stereo_frames as f64);

        self.hw.dcs.begin_frame();
        let mut tms_carry: u32 = 0;

        for vcount in 0..TOTAL_LINES {
            tms_begin_scanline(&mut self.cpu, vcount);

            if render_video && (VIS_MIN_Y..VIS_MAX_Y).contains(&vcount) {
                let params = tms_display_params(&self.cpu, 1);
                let dst_y = usize::from(vcount - VIS_MIN_Y);
                let row_off = dst_y * (SCREEN_W as usize) * 4;
                let row = &mut self.fb.rgba_mut()[row_off..row_off + (SCREEN_W as usize) * 4];
                let vis_min_x =
                    if params.hsblnk > params.heblnk { params.heblnk } else { VIS_MIN_X };
                self.hw.video.render_scanline(row, &params, vis_min_x, SCREEN_W as usize);
            }

            tms_end_scanline(&mut self.cpu, vcount);

            let budget = tms_per_line.saturating_sub(tms_carry);
            tms_carry = tms_carry.saturating_sub(tms_per_line);

            self.hw.dcs_line_rem = DCS_CYCLES_PER_LINE;
            self.hw.dcs_collect_audio = render_audio;
            let tms_total = budget.max(1);
            let mut tms_done = 0u32;
            let mut rem = budget as i32;
            while rem > 0 {
                let chunk = rem.min(if self.hw.dcs.is_input_full() { 8 } else { 64 }) as u32;
                let used = self.cpu.run(&mut self.hw, chunk);
                rem -= used as i32;
                tms_done = tms_done.saturating_add(used);

                if self.hw.video.step_cycles(used) || self.hw.dma_irq_dirty {
                    self.hw.dma_irq_dirty = false;
                    self.cpu.set_irq1(self.hw.video.dma_irq());
                }

                let target_done = ((u64::from(tms_done.min(tms_total))
                    * u64::from(DCS_CYCLES_PER_LINE))
                    / u64::from(tms_total)) as u32;
                let already_done = DCS_CYCLES_PER_LINE - self.hw.dcs_line_rem;
                let delta = target_done.saturating_sub(already_done).min(self.hw.dcs_line_rem);
                if delta > 0 {
                    self.hw.dcs.run_cycles(delta, render_audio);
                    self.hw.dcs_line_rem -= delta;
                }
            }
            if self.hw.penalty_cycles > 0 {
                tms_carry = tms_carry.saturating_add(self.hw.penalty_cycles);
                self.hw.penalty_cycles = 0;
            }

            self.hw.pic.step_cycles(PIC_CYCLES_PER_LINE);
            if self.hw.dcs_line_rem > 0 {
                self.hw.dcs.run_cycles(self.hw.dcs_line_rem, render_audio);
                self.hw.dcs_line_rem = 0;
            }
        }

        if render_audio {
            self.mixer.begin_frame(stereo_frames);
            self.hw.dcs.mix_into(&mut self.mixer, 256);
            self.mixer.finish_frame(false);
        }
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: SCREEN_W, height: SCREEN_H, rgba: self.fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.config = *config;
    }

    fn fast_boot_frames(&self) -> usize {
        360
    }

    fn nvram(&self) -> Option<&[u8]> {
        Some(&self.hw.cmos)
    }

    fn load_nvram(&mut self, data: &[u8]) {
        let len = data.len().min(self.hw.cmos.len());
        self.hw.cmos[..len].copy_from_slice(&data[..len]);
    }

    fn system_ram_words(&self) -> Option<&[u16]> {
        Some(&self.hw.dram)
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"MWUN", 1, |io, _v| {
            self.hw.variant.state(io);
            self.cpu.state(io);
            self.hw.dram.state(io);
            self.hw.cmos.state(io);
            self.hw.cmos_write_enable.state(io);
            self.hw.iodata.state(io);
            self.hw.ioshuffle.state(io);
            self.hw.penalty_cycles.state(io);
            self.hw.video.state(io);
            self.hw.dcs.state(io);
            self.hw.pic.state(io);
            self.mixer.state(io);
            self.audio_phase.state(io);
            if io.loading() {
                self.hw.dram.resize(DRAM_WORDS, 0);
                self.hw.cmos.resize(CMOS_BYTES, 0);
                self.hw.dma_irq_dirty = false;
            }
        });
    }
}
