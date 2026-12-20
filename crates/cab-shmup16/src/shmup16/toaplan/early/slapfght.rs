//! Early Toaplan Slap Fight / Tiger-Heli / Performan / Guardian arcade board driver (`slapfght`).
//!
//! Hardware overview (from audited MAME `mame0289` BSD-3-Clause sources
//! `src/mame/toaplan/slapfght.cpp`, `slapfght.h`, `slapfght_m.cpp`, `slapfght_v.cpp`,
//! and `src/mame/shared/taito68705.cpp`):
//! - Main CPU: Zilog Z80 @ 4 MHz (`perfrman`) or 6 MHz (`tigerh`, `alcon`/`slapfigh`, `grdian`).
//!   Banked 16 KiB window at `$8000..=$BFFF` on `slapfigh`/`grdian` via LS259 Q4.
//! - Audio CPU: Zilog Z80 @ 2 MHz (`perfrman`) or 3 MHz (`tigerh`/`slapfigh`/`grdian`) sharing
//!   2 KiB RAM (`$8800..=$8FFF` on `perfrman`, `$C800..=$CFFF` on others) with periodic maskable
//!   NMI (240 Hz `perfrman`, 360 Hz `tigerh`, 180 Hz `slapfigh`/`grdian`).
//! - Security / I/O MCU: Motorola MC68705P5 @ 3 MHz XTAL (750 kHz E-clock) on original `tigerh`,
//!   `alcon`/`slapfigh`, and `grdian`/`getstarj` boards (`taito68705` / `taito68705tiger`), plus
//!   bootleg protection shims for `tigerhb1`, `getstarb1`, and `getstarb2`.
//! - Sound: Dual General Instrument AY-3-8910 PSGs @ 2 MHz (`perfrman`) or 1.5 MHz (others),
//!   whose I/O ports carry all cabinet joysticks, buttons, coins, starts, and DIP switches.
//! - Video: 256x240 (`perfrman`) or 296x240 (`tigerh`/`slapfigh`/`grdian`), 64x32 BG tilemap
//!   (3bpp on `perfrman`, 4bpp scrolling on others), 64x32 2bpp foreground fix tilemap (except
//!   `perfrman`), buffered 2 KiB 16x16 sprite RAM (3bpp on `perfrman`, 4bpp on others), and
//!   256-entry RGB-444 color PROM palette.

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::levels::{route, ssg};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer, Palette};
use forge_m6805::{Bus as M6805Bus, Cpu as M6805Cpu, Model as M6805Model, port as m6805_port};
use forge_state::{StateIo, Stateful};
use forge_ym2149::Ym2149;
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use crate::shmup16::toaplan::pal4bit;
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

/// Board driver identifier for Early Toaplan Slap Fight / Tiger-Heli / Performan / Guardian hardware.
pub const DRIVER_ID: &str = "slapfght";

/// Total scanlines per frame across all `slapfght` boards (`0..240` visible, `240..270` VBlank).
const VTOTAL: u32 = 270;
/// Visible scanlines per frame.
const VVISIBLE: u32 = 240;
/// Sub-slices per scanline for tight main/audio/MCU synchronization.
const SLICES_PER_LINE: u64 = 4;

/// Hardware sub-variant within the `slapfght` driver family.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
enum SlapfghtVariant {
    /// Performan (Japan / US): 256x240, 4 MHz/2 MHz Z80, 3bpp tiles+sprites, no fix layer, no MCU.
    Perfrman = 0,
    /// Tiger-Heli (US / Japan): 296x240, 6 MHz/3 MHz Z80, 360 Hz sound NMI, inverted-PC 68705 MCU.
    Tigerh = 1,
    /// Tiger-Heli bootleg set 1: no MCU, `$E803` protection stub (`0x73 -> 0x83`).
    Tigerhb1 = 2,
    /// Tiger-Heli bootleg sets 2 & 3: no MCU, `$E803` ignored.
    Tigerhb2 = 3,
    /// Alcon / Slap Fight (A77) / Guardian / Get Star (Japan): banked ROM, 68705 MCU with PB3/4/7 aux.
    Slapfigh = 4,
    /// Slap Fight (A76): same as `Slapfigh`, except flipscreen comes from LS259 bit 1, not MCU PB7.
    SlapfighA = 5,
    /// Slap Fight bootleg set 1: banked ROM, no MCU.
    SlapfighB1 = 6,
    /// Slap Fight bootleg sets 2 & 3: banked ROM, no MCU, remapped scroll ports, `$EC00..=$EFFF` logo ROM.
    SlapfighB2 = 7,
    /// Get Star bootleg set 1: banked ROM, no MCU, patched `$6D56 = 0xC3`, port 0 protection kludge.
    GetstarB1 = 8,
    /// Get Star bootleg set 2: banked ROM, no MCU, `$E803` and port 0 MCU simulation, swapped R/D.
    GetstarB2 = 9,
}

impl SlapfghtVariant {
    fn from_shortname(name: &str) -> Self {
        match name {
            "perfrman" | "perfrmanu" => Self::Perfrman,
            "tigerh" | "tigerhj" => Self::Tigerh,
            "tigerhb1" => Self::Tigerhb1,
            "tigerhb2" | "tigerhb3" => Self::Tigerhb2,
            "slapfigha" => Self::SlapfighA,
            "slapfighb1" => Self::SlapfighB1,
            "slapfighb2" | "slapfighb3" => Self::SlapfighB2,
            "getstarb1" => Self::GetstarB1,
            "getstarb2" => Self::GetstarB2,
            _ => Self::Slapfigh,
        }
    }

    #[inline]
    const fn is_perfrman(self) -> bool {
        matches!(self, Self::Perfrman)
    }

    #[inline]
    const fn is_tigerh_family(self) -> bool {
        matches!(self, Self::Tigerh | Self::Tigerhb1 | Self::Tigerhb2)
    }

    #[inline]
    const fn has_banked_rom(self) -> bool {
        matches!(
            self,
            Self::Slapfigh
                | Self::SlapfighA
                | Self::SlapfighB1
                | Self::SlapfighB2
                | Self::GetstarB1
                | Self::GetstarB2
        )
    }

    #[inline]
    const fn has_mcu(self) -> bool {
        matches!(self, Self::Tigerh | Self::Slapfigh | Self::SlapfighA)
    }

    #[inline]
    const fn audio_clock_hz(self) -> u64 {
        if self.is_perfrman() { 2_000_000 } else { 3_000_000 }
    }

    #[inline]
    const fn ay_clock_hz(self) -> u64 {
        if self.is_perfrman() { 2_000_000 } else { 1_500_000 }
    }

    #[inline]
    const fn sound_nmi_hz(self) -> u64 {
        if self.is_perfrman() {
            240
        } else if self.is_tigerh_family() {
            360
        } else {
            180
        }
    }

    #[inline]
    const fn screen_width(self) -> usize {
        if self.is_perfrman() { 256 } else { 296 }
    }

    #[inline]
    const fn htotal(self) -> u64 {
        if self.is_perfrman() { 344 } else { 388 }
    }

    /// Main Z80 T-states per scanline.
    /// - Performan: `main_clk / (pixel_clk / htotal) = 4M / (5.3333M / 344) = 258` exact.
    /// - Tiger/Slap: `main_clk / (pixel_clk / htotal) = 6M / (6M / 388) = 388` exact.
    #[inline]
    const fn main_cycles_per_line(self) -> u64 {
        if self.is_perfrman() { 258 } else { 388 }
    }

    /// Audio Z80 T-states per scanline (always exact half of main Z80).
    #[inline]
    const fn audio_cycles_per_line(self) -> u64 {
        self.main_cycles_per_line() / 2
    }
}

/// Taito/Toaplan MC68705P5 MCU latch interface (`taito68705.cpp` + `taito68705tiger`).
#[derive(Clone, Debug)]
struct SlapfghtMcu {
    cpu: M6805Cpu,
    rom: [u8; 0x800],
    enabled: bool,
    invert_port_c: bool,
    aux_scroll: bool,
    aux_flip: bool,
    latch_driven: bool,
    host_flag: bool,
    mcu_flag: bool,
    host_latch: u8,
    mcu_latch: u8,
    pa_output: u8,
    pb_output: u8,
    last_z80_sync: u64,
    pending_scrollx_lo: Option<u8>,
    pending_scrollx_hi: Option<u8>,
    pending_flip: Option<bool>,
}

impl SlapfghtMcu {
    fn new(rom_opt: Option<&[u8]>, variant: SlapfghtVariant) -> Self {
        let mut rom = [0xFFu8; 0x800];
        let enabled = if variant.has_mcu() {
            if let Some(src) = rom_opt {
                let len = src.len().min(0x800);
                rom[..len].copy_from_slice(&src[..len]);
                src.iter().any(|&b| b != 0x00 && b != 0xFF)
            } else {
                false
            }
        } else {
            false
        };
        let mut mcu = Self {
            cpu: M6805Cpu::new(M6805Model::Mc68705P3),
            rom,
            enabled,
            invert_port_c: matches!(variant, SlapfghtVariant::Tigerh),
            aux_scroll: matches!(variant, SlapfghtVariant::Slapfigh | SlapfghtVariant::SlapfighA),
            aux_flip: matches!(variant, SlapfghtVariant::Slapfigh),
            latch_driven: false,
            host_flag: false,
            mcu_flag: false,
            host_latch: 0xFF,
            mcu_latch: 0xFF,
            pa_output: 0xFF,
            pb_output: 0xFF,
            last_z80_sync: 0,
            pending_scrollx_lo: None,
            pending_scrollx_hi: None,
            pending_flip: None,
        };
        mcu.hard_reset();
        mcu
    }

    fn hard_reset(&mut self) {
        self.latch_driven = false;
        self.host_flag = false;
        self.mcu_flag = false;
        self.host_latch = 0xFF;
        self.mcu_latch = 0xFF;
        self.pa_output = 0xFF;
        self.pb_output = 0xFF;
        self.last_z80_sync = 0;
        self.pending_scrollx_lo = None;
        self.pending_scrollx_hi = None;
        self.pending_flip = None;
        self.cpu = M6805Cpu::new(M6805Model::Mc68705P3);
        if self.enabled {
            let mut cpu = std::mem::replace(&mut self.cpu, M6805Cpu::new(M6805Model::Mc68705P3));
            let mut bus = SlapfghtMcuBus { mcu: self };
            cpu.reset(&mut bus);
            self.cpu = cpu;
        }
    }

    #[inline]
    fn pa_value(&self) -> u8 {
        self.pa_output & if self.latch_driven { self.host_latch } else { 0xFF }
    }

    #[inline]
    fn host_write(&mut self, data: u8) {
        self.host_flag = true;
        self.host_latch = data;
    }

    #[inline]
    fn host_read(&mut self) -> u8 {
        let res = self.mcu_latch;
        self.mcu_flag = false;
        res
    }

    fn run_to_z80(&mut self, z80_at: u64) {
        let delta_z80 = z80_at.saturating_sub(self.last_z80_sync);
        // 6 MHz Z80 -> 3 MHz XTAL / 4 = 750 kHz MC68705 E-clock (exact 8:1).
        let mcu_delta = delta_z80 / 8;
        if mcu_delta == 0 {
            return;
        }
        self.last_z80_sync += mcu_delta * 8;
        if !self.enabled {
            return;
        }
        let target = self.cpu.cycles() + mcu_delta;
        let mut cpu = std::mem::replace(&mut self.cpu, M6805Cpu::new(M6805Model::Mc68705P3));
        {
            let mut bus = SlapfghtMcuBus { mcu: self };
            cpu.run(&mut bus, target);
        }
        self.cpu = cpu;
    }
}

impl Stateful for SlapfghtMcu {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"SMCU", 1, |io, _| {
            self.cpu.state(io);
            self.enabled.state(io);
            self.latch_driven.state(io);
            self.host_flag.state(io);
            self.mcu_flag.state(io);
            self.host_latch.state(io);
            self.mcu_latch.state(io);
            self.pa_output.state(io);
            self.pb_output.state(io);
            self.last_z80_sync.state(io);
        });
    }
}

struct SlapfghtMcuBus<'a> {
    mcu: &'a mut SlapfghtMcu,
}

impl M6805Bus for SlapfghtMcuBus<'_> {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        self.mcu.rom[usize::from(address & 0x07FF)]
    }

    fn read_port(&mut self, port: u8, _at: u64) -> u8 {
        match port {
            m6805_port::A => {
                if self.mcu.latch_driven {
                    self.mcu.host_latch
                } else {
                    0xFF
                }
            }
            m6805_port::C => {
                let mut val = (if self.mcu.host_flag { 0x01 } else { 0x00 })
                    | (if self.mcu.mcu_flag { 0x00 } else { 0x02 })
                    | 0xFC;
                if self.mcu.invert_port_c {
                    val ^= 0x03;
                }
                val
            }
            _ => 0xFF,
        }
    }

    fn write_port(&mut self, port: u8, value: u8, _ddr: u8, _at: u64) {
        match port {
            m6805_port::A => self.mcu.pa_output = value,
            m6805_port::B => {
                let old_pa = self.mcu.pa_value();
                let old_pb = self.mcu.pb_output;
                // PB1: active-low host latch enable; rising edge clears host_flag + IRQ.
                if (value & 0x02) != 0 {
                    self.mcu.latch_driven = false;
                    if (old_pb & 0x02) == 0 {
                        self.mcu.host_flag = false;
                    }
                } else {
                    self.mcu.latch_driven = true;
                }
                // PB2: active-low MCU semaphore set; falling edge latches Port A into mcu_latch.
                if (value & 0x04) == 0 {
                    self.mcu.mcu_flag = true;
                    if (old_pb & 0x04) != 0 {
                        self.mcu.mcu_latch = old_pa;
                    }
                }
                // Auxiliary peripherals on Slap Fight / Guardian:
                // PB3 falling edge -> scrollx_lo; PB4 falling edge -> scrollx_hi; PB7 -> flipscreen.
                if self.mcu.aux_scroll {
                    if (old_pb & 0x08) != 0 && (value & 0x08) == 0 {
                        self.mcu.pending_scrollx_lo = Some(old_pa);
                    }
                    if (old_pb & 0x10) != 0 && (value & 0x10) == 0 {
                        self.mcu.pending_scrollx_hi = Some(old_pa);
                    }
                }
                if self.mcu.aux_flip && ((value ^ old_pb) & 0x80) != 0 {
                    self.mcu.pending_flip = Some((value & 0x80) == 0);
                }
                self.mcu.pb_output = value;
            }
            _ => {}
        }
    }

    fn irq(&mut self, _at: u64) -> bool {
        self.mcu.host_flag
    }
}

/// Decodes planar 8x8 tiles (2bpp, 3bpp, or 4bpp, MSB plane first) into 1-byte-per-pixel slices.
fn decode_planar_8x8(rom: &[u8], planes: usize) -> Vec<u8> {
    if rom.is_empty() || planes == 0 {
        return Vec::new();
    }
    let plane_size = rom.len() / planes;
    let num_tiles = plane_size / 8;
    let mut out = vec![0u8; num_tiles * 64];
    for tile in 0..num_tiles {
        let dst_base = tile * 64;
        for row in 0..8 {
            let row_off = tile * 8 + row;
            for col in 0..8 {
                let bit = 7 - col;
                let mut pen = 0u8;
                for p in 0..planes {
                    let b = rom[p * plane_size + row_off];
                    pen = (pen << 1) | ((b >> bit) & 1);
                }
                out[dst_base + row * 8 + col] = pen;
            }
        }
    }
    out
}

/// Decodes planar 16x16 sprites (3bpp or 4bpp, MSB plane first, 32 bytes/plane) into 1-byte/pixel.
fn decode_planar_16x16(rom: &[u8], planes: usize) -> Vec<u8> {
    if rom.is_empty() || planes == 0 {
        return Vec::new();
    }
    let plane_size = rom.len() / planes;
    let num_sprites = plane_size / 32;
    let mut out = vec![0u8; num_sprites * 256];
    for spr in 0..num_sprites {
        let dst_base = spr * 256;
        for row in 0..16 {
            let row_off = spr * 32 + row * 2;
            for col in 0..16 {
                let byte_idx = col >> 3;
                let bit = 7 - (col & 7);
                let mut pen = 0u8;
                for p in 0..planes {
                    let b = rom[p * plane_size + row_off + byte_idx];
                    pen = (pen << 1) | ((b >> bit) & 1);
                }
                out[dst_base + row * 16 + col] = pen;
            }
        }
    }
    out
}

/// Early Toaplan `slapfght` board driver instance.
pub struct SlapfghtDriver {
    rom_set: &'static RomSetDesc,
    variant: SlapfghtVariant,
    shortname: &'static str,

    main_rom: Vec<u8>,
    audio_rom: Vec<u8>,
    /// Decoded 8x8 tiles: on `Perfrman` this is 3bpp PF1 (`gfx1`); on others this is 2bpp FIX (`gfx1`).
    gfx1_tiles: Vec<u8>,
    gfx1_count: usize,
    /// Decoded BG/Sprite layer 2: on `Perfrman` 3bpp 16x16 sprites (`gfx2`); on others 4bpp 8x8 PF1 (`gfx2`).
    gfx2_tiles: Vec<u8>,
    gfx2_count: usize,
    /// Decoded 4bpp 16x16 sprites (`gfx3`) on `tigerh`/`slapfigh`/`grdian`.
    gfx3_sprites: Vec<u8>,
    gfx3_count: usize,

    main_cpu: Z80Cpu,
    audio_cpu: Z80Cpu,
    mcu: SlapfghtMcu,
    ay1: Ym2149,
    ay2: Ym2149,
    ay1_addr: u8,
    ay2_addr: u8,

    work_ram: [u8; 0x800],
    shared_ram: [u8; 0x800],
    audio_extra_ram: [u8; 0x3000],
    videoram: [u8; 0x800],
    colorram: [u8; 0x800],
    fixvideoram: [u8; 0x800],
    fixcolorram: [u8; 0x800],
    spriteram: [u8; 0x800],
    spriteram_buf: [u8; 0x800],

    main_bank: u8,
    palette_bank: u8,
    flip_screen: bool,
    scrollx_lo: u8,
    scrollx_hi: u8,
    scrolly: u8,

    main_irq_enabled: bool,
    main_irq_pending: bool,
    sound_reset: bool,
    sound_nmi_enabled: bool,
    in_vblank: bool,

    // Bootleg protection / MCU simulation state (`slapfght_m.cpp`).
    tigerhb_cmd: u8,
    getstar_status_state: u8,
    getstar_cmd: u8,
    gs_a: u8,
    gs_d: u8,
    gs_e: u8,
    last_main_pc: u16,
    last_main_bc: u16,
    last_main_de: u16,

    // Live inputs & config.
    in0: u8,
    in1: u8,
    dsw1: u8,
    dsw2: u8,
    config: DriverConfig,

    // Timing & audio synthesis.
    nmi_accum: u64,
    ay_clk_num_accum: u64,
    ay_clock_accum: u64,
    ay_step_sum: f32,
    ay_step_count: u8,
    dc_prev_in: f32,
    dc_prev_out: f32,
    audio_sample_accum: u64,
    ay_mono_buf: Vec<i16>,
    audio_mixer: AudioMixer,

    palette: Palette,
    framebuffer: Framebuffer,
    frame_count: u64,
}

impl SlapfghtDriver {
    /// Creates a new `slapfght` driver from a loaded ROM set and configuration.
    ///
    /// # Errors
    /// Returns an error if required ROM regions (`maincpu`, `audiocpu`, `gfx1`, `gfx2`, `proms`)
    /// are missing.
    pub fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let shortname = rom_set.desc.shortname;
        let variant = SlapfghtVariant::from_shortname(shortname);

        let main_src = rom_set
            .region("maincpu")
            .ok_or_else(|| format!("slapfght: missing 'maincpu' region for {shortname}"))?;
        let mut main_rom = vec![0xFFu8; main_src.len().max(0x18000)];
        main_rom[..main_src.len()].copy_from_slice(main_src);
        if variant == SlapfghtVariant::GetstarB1 && main_rom.len() > 0x6D56 {
            // MAME `init_getstarb1`: bypasses corrupted ROM checksum jump.
            main_rom[0x6D56] = 0xC3;
        }

        let audio_src = rom_set
            .region("audiocpu")
            .ok_or_else(|| format!("slapfght: missing 'audiocpu' region for {shortname}"))?;
        let mut audio_rom = vec![0xFFu8; audio_src.len().max(0x2000)];
        audio_rom[..audio_src.len()].copy_from_slice(audio_src);

        let gfx1_src = rom_set
            .region("gfx1")
            .ok_or_else(|| format!("slapfght: missing 'gfx1' region for {shortname}"))?;
        let gfx2_src = rom_set
            .region("gfx2")
            .ok_or_else(|| format!("slapfght: missing 'gfx2' region for {shortname}"))?;

        let (gfx1_tiles, gfx2_tiles, gfx3_sprites) = if variant.is_perfrman() {
            (decode_planar_8x8(gfx1_src, 3), decode_planar_16x16(gfx2_src, 3), Vec::new())
        } else {
            let gfx3_src = rom_set
                .region("gfx3")
                .ok_or_else(|| format!("slapfght: missing 'gfx3' region for {shortname}"))?;
            (
                decode_planar_8x8(gfx1_src, 2),
                decode_planar_8x8(gfx2_src, 4),
                decode_planar_16x16(gfx3_src, 4),
            )
        };
        let gfx1_count = gfx1_tiles.len() / 64;
        let gfx2_count =
            if variant.is_perfrman() { gfx2_tiles.len() / 256 } else { gfx2_tiles.len() / 64 };
        let gfx3_count = gfx3_sprites.len() / 256;

        let mut palette = Palette::new(256);
        if let Some(proms) = rom_set.region("proms")
            && proms.len() >= 0x300
        {
            for i in 0..256 {
                let r = pal4bit(proms[i]);
                let g = pal4bit(proms[0x100 + i]);
                let b = pal4bit(proms[0x200 + i]);
                palette.set_rgb(i, r, g, b);
            }
        }

        let mcu = SlapfghtMcu::new(rom_set.region("bmcu:mcu"), variant);

        let mut driver = Self {
            rom_set: rom_set.desc,
            variant,
            shortname,
            main_rom,
            audio_rom,
            gfx1_tiles,
            gfx1_count,
            gfx2_tiles,
            gfx2_count,
            gfx3_sprites,
            gfx3_count,
            main_cpu: crate::z80::power_on(),
            audio_cpu: crate::z80::power_on(),
            mcu,
            ay1: Ym2149::ay38910(),
            ay2: Ym2149::ay38910(),
            ay1_addr: 0,
            ay2_addr: 0,
            work_ram: [0; 0x800],
            shared_ram: [0; 0x800],
            audio_extra_ram: [0; 0x3000],
            videoram: [0; 0x800],
            colorram: [0; 0x800],
            fixvideoram: [0; 0x800],
            fixcolorram: [0; 0x800],
            spriteram: [0; 0x800],
            spriteram_buf: [0; 0x800],
            main_bank: 0,
            palette_bank: 0,
            flip_screen: false,
            scrollx_lo: 0,
            scrollx_hi: 0,
            scrolly: 0,
            main_irq_enabled: false,
            main_irq_pending: false,
            sound_reset: true,
            sound_nmi_enabled: false,
            in_vblank: false,
            tigerhb_cmd: 0,
            getstar_status_state: 0,
            getstar_cmd: 0,
            gs_a: 0,
            gs_d: 0,
            gs_e: 0,
            last_main_pc: 0,
            last_main_bc: 0,
            last_main_de: 0,
            in0: 0xFF,
            in1: 0xFF,
            dsw1: 0xFF,
            dsw2: 0xFF,
            config: *config,
            nmi_accum: 0,
            ay_clk_num_accum: 0,
            ay_clock_accum: 0,
            ay_step_sum: 0.0,
            ay_step_count: 0,
            dc_prev_in: 0.0,
            dc_prev_out: 0.0,
            audio_sample_accum: 0,
            ay_mono_buf: Vec::with_capacity(2048),
            audio_mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            palette,
            framebuffer: Framebuffer::new(variant.screen_width() as u32, VVISIBLE),
            frame_count: 0,
        };
        driver.refresh_dips(false);
        driver.reset();
        Ok(driver)
    }

    fn refresh_dips(&mut self, service_active: bool) {
        let (mut d1, mut d2) = match self.shortname {
            "perfrman" | "perfrmanu" => (0xEFu8, 0x77u8),
            "tigerh" | "tigerhj" | "tigerhb1" | "tigerhb2" | "tigerhb3" => (0x6Fu8, 0xEBu8),
            "alcon" | "slapfigh" | "slapfigha" | "slapfighb1" | "slapfighb2" | "slapfighb3" => {
                (0x7Fu8, 0xFFu8)
            }
            "grdian" => (0xEFu8, 0xF7u8),
            "getstarb2" => (0xEFu8, 0xFEu8),
            // getstarj, getstarb1
            _ => (0xEFu8, 0xFFu8),
        };

        let is_slapfigh_dsw = matches!(
            self.shortname,
            "alcon" | "slapfigh" | "slapfigha" | "slapfighb1" | "slapfighb2" | "slapfighb3"
        );

        if self.config.free_play && !is_slapfigh_dsw {
            // Coinage 0x00 = Free Play on perfrman / tigerh / grdian.
            d1 &= !0x07;
        }

        if self.config.difficulty != Difficulty::Default {
            if is_slapfigh_dsw {
                let bits = match self.config.difficulty {
                    Difficulty::Easiest | Difficulty::Easy => 0x40,
                    Difficulty::Normal | Difficulty::Default => 0xC0,
                    Difficulty::Hard => 0x80,
                    Difficulty::Hardest => 0x00,
                };
                d2 = (d2 & !0xC0) | bits;
            } else {
                let bits = match self.config.difficulty {
                    Difficulty::Easiest | Difficulty::Easy => 0x0C,
                    Difficulty::Normal | Difficulty::Default => 0x08,
                    Difficulty::Hard => 0x04,
                    Difficulty::Hardest => 0x00,
                };
                d2 = (d2 & !0x0C) | bits;
            }
        }

        if service_active {
            if is_slapfigh_dsw {
                d2 &= !0x02;
            } else {
                d1 &= !0x40;
            }
        }

        self.dsw1 = d1;
        self.dsw2 = d2;
        self.ay2.set_port_a(d1);
        self.ay2.set_port_b(d2);
    }

    fn update_inputs(&mut self, input: &FrameInput) {
        let p1 = input.pads[0];
        let p2 = input.pads[1];
        let mut in0 = 0xFFu8;

        if self.variant == SlapfghtVariant::GetstarB2 {
            // RIGHT (bit 1) and DOWN (bit 2) are swapped on getstarb2.
            if p1.has(ArcadePad::UP) {
                in0 &= !0x01;
            }
            if p1.has(ArcadePad::RIGHT) {
                in0 &= !0x02;
            }
            if p1.has(ArcadePad::DOWN) {
                in0 &= !0x04;
            }
            if p1.has(ArcadePad::LEFT) {
                in0 &= !0x08;
            }
            if p2.has(ArcadePad::UP) {
                in0 &= !0x10;
            }
            if p2.has(ArcadePad::RIGHT) {
                in0 &= !0x20;
            }
            if p2.has(ArcadePad::DOWN) {
                in0 &= !0x40;
            }
            if p2.has(ArcadePad::LEFT) {
                in0 &= !0x80;
            }
        } else {
            if p1.has(ArcadePad::UP) {
                in0 &= !0x01;
            }
            if p1.has(ArcadePad::DOWN) {
                in0 &= !0x02;
            }
            if p1.has(ArcadePad::RIGHT) {
                in0 &= !0x04;
            }
            if p1.has(ArcadePad::LEFT) {
                in0 &= !0x08;
            }
            if p2.has(ArcadePad::UP) {
                in0 &= !0x10;
            }
            if p2.has(ArcadePad::DOWN) {
                in0 &= !0x20;
            }
            if p2.has(ArcadePad::RIGHT) {
                in0 &= !0x40;
            }
            if p2.has(ArcadePad::LEFT) {
                in0 &= !0x80;
            }
        }

        let mut in1 = 0xFFu8;
        if self.variant.is_tigerh_family() {
            // Tiger-Heli has BTN1 on bit 0, BTN2 on bit 1.
            if p1.has(ArcadePad::BTN1) {
                in1 &= !0x01;
            }
            if p1.has(ArcadePad::BTN2) {
                in1 &= !0x02;
            }
            if p2.has(ArcadePad::BTN1) {
                in1 &= !0x04;
            }
            if p2.has(ArcadePad::BTN2) {
                in1 &= !0x08;
            }
        } else {
            // Generic slapfght layout: BTN2 on bit 0, BTN1 on bit 1.
            if p1.has(ArcadePad::BTN2) {
                in1 &= !0x01;
            }
            if p1.has(ArcadePad::BTN1) {
                in1 &= !0x02;
            }
            if p2.has(ArcadePad::BTN2) {
                in1 &= !0x04;
            }
            if p2.has(ArcadePad::BTN1) {
                in1 &= !0x08;
            }
        }

        if p1.has(ArcadePad::START) {
            in1 &= !0x10;
        }
        if p2.has(ArcadePad::START) {
            in1 &= !0x20;
        }
        if p1.has(ArcadePad::COIN) || p1.has(ArcadePad::SERVICE) {
            in1 &= !0x40;
        }
        if p2.has(ArcadePad::COIN) {
            in1 &= !0x80;
        }

        self.in0 = in0;
        self.in1 = in1;
        self.ay1.set_port_a(in0);
        self.ay1.set_port_b(in1);
        self.refresh_dips(input.service_active || p1.has(ArcadePad::TEST));
    }

    fn apply_mcu_aux(&mut self) {
        if let Some(lo) = self.mcu.pending_scrollx_lo.take() {
            self.scrollx_lo = lo;
        }
        if let Some(hi) = self.mcu.pending_scrollx_hi.take() {
            self.scrollx_hi = hi;
        }
        if let Some(flip) = self.mcu.pending_flip.take() {
            self.flip_screen = flip;
        }
    }

    fn write_mainlatch(&mut self, offset: u8) {
        let bit = (offset >> 1) & 7;
        let state = (offset & 1) != 0;
        match bit {
            0 => {
                // Sound CPU reset (active low).
                let was_reset = self.sound_reset;
                self.sound_reset = !state;
                if !state {
                    self.sound_nmi_enabled = false;
                } else if was_reset {
                    self.audio_cpu.reset();
                }
            }
            1 => {
                // Flip screen (active low) on perfrman, tigerh*, slapfigha.
                if matches!(
                    self.variant,
                    SlapfghtVariant::Perfrman
                        | SlapfghtVariant::Tigerh
                        | SlapfghtVariant::Tigerhb1
                        | SlapfghtVariant::Tigerhb2
                        | SlapfghtVariant::SlapfighA
                ) {
                    self.flip_screen = !state;
                }
            }
            3 => {
                // Main Z80 VBlank IRQ enable.
                self.main_irq_enabled = state;
                if !state {
                    self.main_irq_pending = false;
                }
            }
            4 => {
                // Main ROM bank select ($8000..=$BFFF) on slapfigh/grdian.
                if self.variant.has_banked_rom() {
                    self.main_bank = u8::from(state);
                }
            }
            6 => {
                // Sprite palette bank select on perfrman.
                if self.variant.is_perfrman() {
                    self.palette_bank = u8::from(state);
                }
            }
            _ => {}
        }
    }

    fn main_io_read(&mut self, port: u8, at: u64) -> u8 {
        if port != 0 {
            return 0xFF;
        }
        match self.variant {
            SlapfghtVariant::Tigerh | SlapfghtVariant::Slapfigh | SlapfghtVariant::SlapfighA => {
                self.mcu.run_to_z80(at);
                self.apply_mcu_aux();
                u8::from(self.in_vblank)
                    | if !self.mcu.host_flag { 0x02 } else { 0x00 }
                    | if !self.mcu.mcu_flag { 0x04 } else { 0x00 }
            }
            SlapfghtVariant::GetstarB1 => match self.last_main_pc {
                0x6D1E | 0x6AF5 => 0,
                0x6D24 => 6,
                0x6D2C | 0x6AD6 | 0x6AE4 => 2,
                0x6D34 => 4,
                _ => u8::from(self.in_vblank),
            },
            SlapfghtVariant::GetstarB2 => {
                const STATES: [u8; 3] = [0xC7, 0x55, 0x00];
                let ret = STATES[usize::from(self.getstar_status_state % 3)];
                self.getstar_status_state = (self.getstar_status_state + 1) % 3;
                ret
            }
            _ => u8::from(self.in_vblank),
        }
    }

    fn read_e803(&mut self, at: u64) -> u8 {
        match self.variant {
            SlapfghtVariant::Tigerh | SlapfghtVariant::Slapfigh | SlapfghtVariant::SlapfighA => {
                self.mcu.run_to_z80(at);
                self.apply_mcu_aux();
                self.mcu.host_read()
            }
            SlapfghtVariant::Tigerhb1 => {
                if self.tigerhb_cmd == 0x73 {
                    0x83
                } else {
                    0x00
                }
            }
            SlapfghtVariant::GetstarB2 => {
                const LGSB2_LIVES: [u8; 4] = [0x00, 0x03, 0x04, 0x05];
                match self.last_main_pc {
                    0x056E | 0x056F => 0x00,
                    0x0570 => 0x01,
                    0x0577 => 0x05 ^ 0x56,
                    0x6B04 => LGSB2_LIVES[usize::from(self.gs_a & 3)],
                    _ => 0x00,
                }
            }
            _ => 0x00,
        }
    }

    fn write_e803(&mut self, data: u8, at: u64) {
        match self.variant {
            SlapfghtVariant::Tigerh | SlapfghtVariant::Slapfigh | SlapfghtVariant::SlapfighA => {
                self.mcu.run_to_z80(at);
                self.apply_mcu_aux();
                self.mcu.host_write(data);
            }
            SlapfghtVariant::Tigerhb1 => {
                self.tigerhb_cmd = if data == 0x73 { 0x73 } else { 0x00 };
            }
            SlapfghtVariant::SlapfighB2 => {
                self.scrollx_lo = data;
            }
            SlapfghtVariant::GetstarB2 => {
                if self.last_main_pc == 0x6AE2 {
                    self.getstar_cmd = 0;
                    self.gs_a = 0;
                    self.gs_d = 0;
                    self.gs_e = 0;
                } else if self.last_main_pc == 0x6AF3 {
                    self.getstar_cmd = 0;
                    self.gs_a = (self.last_main_bc & 0xFF) as u8;
                    self.gs_d = (self.last_main_de >> 8) as u8;
                    self.gs_e = (self.last_main_de & 0xFF) as u8;
                }
            }
            _ => {}
        }
    }

    fn step_ay_clocks(&mut self, clocks: u64, render_audio: bool) {
        self.ay_clock_accum += clocks;
        // Native AY-3-8910 step is 8 input clocks (`ay_clock / 8`).
        // Box-average 4 consecutive native steps -> exact `ay_clock / 32` (46.875 kHz / 62.5 kHz)
        // fed into `AudioMixer::mix_resampled_mono`.
        while self.ay_clock_accum >= 8 {
            self.ay_clock_accum -= 8;
            self.ay1.clock_many(8);
            self.ay2.clock_many(8);
            if render_audio {
                self.ay_step_sum += self.ay1.output() + self.ay2.output();
                self.ay_step_count += 1;
                if self.ay_step_count == 4 {
                    let avg = self.ay_step_sum * 0.25;
                    self.ay_step_sum = 0.0;
                    self.ay_step_count = 0;
                    // Gentle DC blocker removes unipolar PSG offset while preserving exact 0 when silent.
                    let ac =
                        if avg == 0.0 && self.dc_prev_in == 0.0 && self.dc_prev_out.abs() < 1e-6 {
                            self.dc_prev_out = 0.0;
                            0.0
                        } else {
                            let y = avg - self.dc_prev_in + 0.995 * self.dc_prev_out;
                            self.dc_prev_in = avg;
                            self.dc_prev_out = y;
                            y
                        };
                    let sample = ((ac * 5_000.0) as i32).clamp(-32768, 32767) as i16;
                    self.ay_mono_buf.push(sample);
                }
            }
        }
    }

    fn render_frame(&mut self) {
        if self.variant.is_perfrman() {
            self.render_perfrman();
        } else {
            self.render_slapfight();
        }
    }

    fn render_perfrman(&mut self) {
        self.draw_perfrman_tilemap(true);
        self.draw_perfrman_sprites(0);
        self.draw_perfrman_sprites(1);
        self.draw_perfrman_tilemap(false);
        self.draw_perfrman_sprites(2);
        self.draw_perfrman_sprites(3);
    }

    fn draw_perfrman_tilemap(&mut self, opaque: bool) {
        let w = self.framebuffer.width() as usize;
        let h = self.framebuffer.height() as usize;
        let flip = self.flip_screen;
        // MAME: `m_pf1_tilemap->set_scrolldy(-16, 0)` on 64x32 (512x256) tilemap.
        let tile_count = self.gfx1_count;
        if tile_count == 0 {
            return;
        }
        for sy in 0..h {
            let map_y = if !flip { (sy + 16) & 0xFF } else { (h - 1 - sy) & 0xFF };
            let tile_row = (map_y >> 3) * 64;
            let py = map_y & 7;
            for sx in 0..w {
                let map_x = if !flip { sx & 0x1FF } else { (w - 1 - sx) & 0x1FF };
                let idx = tile_row + (map_x >> 3);
                let tile = (usize::from(self.videoram[idx])
                    | (usize::from(self.colorram[idx] & 0x03) << 8))
                    % tile_count;
                let color = usize::from((self.colorram[idx] >> 3) & 0x0F);
                let px = map_x & 7;
                let pen = self.gfx1_tiles[tile * 64 + py * 8 + px];
                if opaque || pen != 0 {
                    let rgba = self.palette.get(color * 8 + usize::from(pen));
                    let off = (sy * w + sx) * 4;
                    self.framebuffer.rgba_mut()[off..off + 4].copy_from_slice(&rgba);
                }
            }
        }
    }

    fn draw_perfrman_sprites(&mut self, layer: u8) {
        let sprite_count = self.gfx2_count;
        if sprite_count == 0 {
            return;
        }
        let w = self.framebuffer.width() as i32;
        let h = self.framebuffer.height() as i32;
        let flip = self.flip_screen;
        let pal_bank = usize::from(self.palette_bank);

        for offs in (0..0x800).step_by(4) {
            let b0 = self.spriteram_buf[offs];
            let b1 = self.spriteram_buf[offs + 1];
            let b2 = self.spriteram_buf[offs + 2];
            let b3 = self.spriteram_buf[offs + 3];
            let pri = (b2 >> 6) & 3;
            if pri != layer {
                continue;
            }
            let code = usize::from(b0) % sprite_count;
            let mut sy = i32::from(b3) - 17;
            let mut sx = i32::from(b1) - 13;
            let color = usize::from(((b2 >> 1) & 3) | ((b2 << 2) & 4)) | (pal_bank << 3);
            let mut fx = false;
            let mut fy = false;
            if flip {
                sy = (206 - sy) & 0xFF;
                sx = 284 - sx;
                fx = true;
                fy = true;
            }
            let base = code * 256;
            for py in 0..16i32 {
                let dy = sy + py;
                if dy < 0 || dy >= h {
                    continue;
                }
                let ty = if fy { 15 - py } else { py } as usize;
                for px in 0..16i32 {
                    let dx = sx + px;
                    if dx < 0 || dx >= w {
                        continue;
                    }
                    let tx = if fx { 15 - px } else { px } as usize;
                    let pen = self.gfx2_tiles[base + ty * 16 + tx];
                    if pen != 0 {
                        let rgba = self.palette.get(128 + color * 8 + usize::from(pen));
                        let off = (dy as usize * w as usize + dx as usize) * 4;
                        self.framebuffer.rgba_mut()[off..off + 4].copy_from_slice(&rgba);
                    }
                }
            }
        }
    }

    fn render_slapfight(&mut self) {
        let w = self.framebuffer.width() as usize;
        let h = self.framebuffer.height() as usize;
        let flip = self.flip_screen;
        let scrollx = ((i32::from(self.scrollx_hi) << 8) | i32::from(self.scrollx_lo)) & 0x1FF;
        let scrolly = i32::from(self.scrolly);

        // 1. PF1 background tilemap (64x32 = 512x256, 4bpp, opaque).
        // MAME: `m_pf1_tilemap->set_scrolldy(-17, -1)`.
        let pf1_count = self.gfx2_count;
        if pf1_count > 0 {
            for sy in 0..h {
                let map_y = if !flip {
                    (sy as i32 + scrolly + 17).rem_euclid(256) as usize
                } else {
                    (h as i32 - 1 - sy as i32 + 1 + scrolly).rem_euclid(256) as usize
                };
                let tile_row = (map_y >> 3) * 64;
                let py = map_y & 7;
                for sx in 0..w {
                    let map_x = if !flip {
                        (sx as i32 + scrollx).rem_euclid(512) as usize
                    } else {
                        (w as i32 - 1 - sx as i32 + scrollx).rem_euclid(512) as usize
                    };
                    let idx = tile_row + (map_x >> 3);
                    let tile = (usize::from(self.videoram[idx])
                        | (usize::from(self.colorram[idx] & 0x0F) << 8))
                        % pf1_count;
                    let color = usize::from((self.colorram[idx] >> 4) & 0x0F);
                    let px = map_x & 7;
                    let pen = self.gfx2_tiles[tile * 64 + py * 8 + px];
                    let rgba = self.palette.get(color * 16 + usize::from(pen));
                    let off = (sy * w + sx) * 4;
                    self.framebuffer.rgba_mut()[off..off + 4].copy_from_slice(&rgba);
                }
            }
        }

        // 2. 16x16 4bpp sprites (`gfx3`, transparent pen 0).
        let spr_count = self.gfx3_count;
        if spr_count > 0 {
            let wi = w as i32;
            let hi = h as i32;
            for offs in (0..0x800).step_by(4) {
                let b0 = self.spriteram_buf[offs];
                let b1 = self.spriteram_buf[offs + 1];
                let b2 = self.spriteram_buf[offs + 2];
                let b3 = self.spriteram_buf[offs + 3];
                let code = (usize::from(b0) | (usize::from(b2 & 0xC0) << 2)) % spr_count;
                let mut sy = i32::from(b3) - 17;
                let mut sx = (i32::from(b1) | (i32::from(b2 & 0x01) << 8)) - 13;
                let color = usize::from((b2 >> 1) & 0x0F);
                let mut fx = false;
                let mut fy = false;
                if flip {
                    sy = (206 - sy) & 0xFF;
                    sx = 284 - sx;
                    fx = true;
                    fy = true;
                }
                if sy > 256 - 8 {
                    sy -= 256;
                }
                let base = code * 256;
                for py in 0..16i32 {
                    let dy = sy + py;
                    if dy < 0 || dy >= hi {
                        continue;
                    }
                    let ty = if fy { 15 - py } else { py } as usize;
                    for px in 0..16i32 {
                        let dx = sx + px;
                        if dx < 0 || dx >= wi {
                            continue;
                        }
                        let tx = if fx { 15 - px } else { px } as usize;
                        let pen = self.gfx3_sprites[base + ty * 16 + tx];
                        if pen != 0 {
                            let rgba = self.palette.get(color * 16 + usize::from(pen));
                            let off = (dy as usize * w + dx as usize) * 4;
                            self.framebuffer.rgba_mut()[off..off + 4].copy_from_slice(&rgba);
                        }
                    }
                }
            }
        }

        // 3. Foreground fix tilemap (64x32 = 512x256, 2bpp, pen 0 transparent).
        // MAME: `m_fix_tilemap->set_scrolldy(-16, 0)`.
        let fix_count = self.gfx1_count;
        if fix_count > 0 {
            for sy in 0..h {
                let map_y = if !flip { (sy + 16) & 0xFF } else { (h - 1 - sy) & 0xFF };
                let tile_row = (map_y >> 3) * 64;
                let py = map_y & 7;
                for sx in 0..w {
                    let map_x = if !flip { sx & 0x1FF } else { (w - 1 - sx) & 0x1FF };
                    let idx = tile_row + (map_x >> 3);
                    let tile = (usize::from(self.fixvideoram[idx])
                        | (usize::from(self.fixcolorram[idx] & 0x03) << 8))
                        % fix_count;
                    let color = usize::from((self.fixcolorram[idx] >> 2) & 0x3F);
                    let px = map_x & 7;
                    let pen = self.gfx1_tiles[tile * 64 + py * 8 + px];
                    if pen != 0 {
                        let rgba = self.palette.get(color * 4 + usize::from(pen));
                        let off = (sy * w + sx) * 4;
                        self.framebuffer.rgba_mut()[off..off + 4].copy_from_slice(&rgba);
                    }
                }
            }
        }
    }
}

struct SlapfghtMainBus<'a> {
    drv: &'a mut SlapfghtDriver,
}

impl Z80Bus for SlapfghtMainBus<'_> {
    fn fetch(&mut self, address: u16, at: u64) -> u8 {
        self.drv.last_main_pc = address.wrapping_add(1);
        self.read(address, at)
    }

    fn read(&mut self, address: u16, at: u64) -> u8 {
        if self.drv.variant.is_perfrman() {
            match address {
                0x0000..=0x7FFF => self.drv.main_rom[usize::from(address)],
                0x8000..=0x87FF => self.drv.work_ram[usize::from(address - 0x8000)],
                0x8800..=0x8FFF => self.drv.shared_ram[usize::from(address - 0x8800)],
                0x9000..=0x97FF => self.drv.videoram[usize::from(address - 0x9000)],
                0x9800..=0x9FFF => self.drv.colorram[usize::from(address - 0x9800)],
                0xA000..=0xA7FF => self.drv.spriteram[usize::from(address - 0xA000)],
                _ => 0xFF,
            }
        } else {
            match address {
                0x0000..=0x7FFF => self.drv.main_rom[usize::from(address)],
                0x8000..=0xBFFF => {
                    if self.drv.variant.has_banked_rom() {
                        let base = 0x10000 + usize::from(self.drv.main_bank & 1) * 0x4000;
                        let off = base + usize::from(address - 0x8000);
                        self.drv.main_rom.get(off).copied().unwrap_or(0xFF)
                    } else {
                        self.drv.main_rom[usize::from(address)]
                    }
                }
                0xC000..=0xC7FF => self.drv.work_ram[usize::from(address - 0xC000)],
                0xC800..=0xCFFF => self.drv.shared_ram[usize::from(address - 0xC800)],
                0xD000..=0xD7FF => self.drv.videoram[usize::from(address - 0xD000)],
                0xD800..=0xDFFF => self.drv.colorram[usize::from(address - 0xD800)],
                0xE000..=0xE7FF => self.drv.spriteram[usize::from(address - 0xE000)],
                0xE803 => self.drv.read_e803(at),
                0xEC00..=0xEFFF if self.drv.variant == SlapfghtVariant::SlapfighB2 => {
                    self.drv.main_rom.get(usize::from(address)).copied().unwrap_or(0xFF)
                }
                0xF000..=0xF7FF => self.drv.fixvideoram[usize::from(address - 0xF000)],
                0xF800..=0xFFFF => self.drv.fixcolorram[usize::from(address - 0xF800)],
                _ => 0xFF,
            }
        }
    }

    fn write(&mut self, address: u16, value: u8, at: u64) {
        if self.drv.variant.is_perfrman() {
            match address {
                0x8000..=0x87FF => self.drv.work_ram[usize::from(address - 0x8000)] = value,
                0x8800..=0x8FFF => self.drv.shared_ram[usize::from(address - 0x8800)] = value,
                0x9000..=0x97FF => self.drv.videoram[usize::from(address - 0x9000)] = value,
                0x9800..=0x9FFF => self.drv.colorram[usize::from(address - 0x9800)] = value,
                0xA000..=0xA7FF => self.drv.spriteram[usize::from(address - 0xA000)] = value,
                _ => {}
            }
        } else {
            match address {
                0xC000..=0xC7FF => self.drv.work_ram[usize::from(address - 0xC000)] = value,
                0xC800..=0xCFFF => self.drv.shared_ram[usize::from(address - 0xC800)] = value,
                0xD000..=0xD7FF => self.drv.videoram[usize::from(address - 0xD000)] = value,
                0xD800..=0xDFFF => self.drv.colorram[usize::from(address - 0xD800)] = value,
                0xE000..=0xE7FF => self.drv.spriteram[usize::from(address - 0xE000)] = value,
                0xE800 => {
                    if self.drv.variant == SlapfghtVariant::SlapfighB2 {
                        self.drv.scrollx_hi = value;
                    } else {
                        self.drv.scrollx_lo = value;
                    }
                }
                0xE801 => {
                    if self.drv.variant != SlapfghtVariant::SlapfighB2 {
                        self.drv.scrollx_hi = value;
                    }
                }
                0xE802 => self.drv.scrolly = value,
                0xE803 => self.drv.write_e803(value, at),
                0xF000..=0xF7FF => self.drv.fixvideoram[usize::from(address - 0xF000)] = value,
                0xF800..=0xFFFF => self.drv.fixcolorram[usize::from(address - 0xF800)] = value,
                _ => {}
            }
        }
    }

    fn input(&mut self, port: u16, at: u64) -> u8 {
        self.drv.main_io_read((port & 0xFF) as u8, at)
    }

    fn output(&mut self, port: u16, _value: u8, _at: u64) -> u32 {
        let p = (port & 0xFF) as u8;
        if p <= 0x0F {
            self.drv.write_mainlatch(p);
        }
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        self.drv.main_irq_pending && self.drv.main_irq_enabled
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        self.drv.main_irq_pending = false;
        0xFF
    }
}

struct SlapfghtAudioBus<'a> {
    drv: &'a mut SlapfghtDriver,
}

impl Z80Bus for SlapfghtAudioBus<'_> {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        match address {
            0x0000..=0x1FFF => self.drv.audio_rom[usize::from(address)],
            0x8800..=0x8FFF if self.drv.variant.is_perfrman() => {
                self.drv.shared_ram[usize::from(address - 0x8800)]
            }
            0xA081 => self.drv.ay1.read(self.drv.ay1_addr),
            0xA091 => self.drv.ay2.read(self.drv.ay2_addr),
            0xC800..=0xCFFF if !self.drv.variant.is_perfrman() => {
                self.drv.shared_ram[usize::from(address - 0xC800)]
            }
            0xD000..=0xFFFF if !self.drv.variant.is_perfrman() => {
                self.drv.audio_extra_ram[usize::from(address - 0xD000)]
            }
            _ => 0xFF,
        }
    }

    fn write(&mut self, address: u16, value: u8, _at: u64) {
        match address {
            0x8800..=0x8FFF if self.drv.variant.is_perfrman() => {
                self.drv.shared_ram[usize::from(address - 0x8800)] = value;
            }
            0xA080 => self.drv.ay1_addr = value & 0x0F,
            0xA082 => self.drv.ay1.write(self.drv.ay1_addr, value),
            0xA090 => self.drv.ay2_addr = value & 0x0F,
            0xA092 => self.drv.ay2.write(self.drv.ay2_addr, value),
            0xA0E0 => self.drv.sound_nmi_enabled = true,
            0xA0F0 => self.drv.sound_nmi_enabled = false,
            0xC800..=0xCFFF if !self.drv.variant.is_perfrman() => {
                self.drv.shared_ram[usize::from(address - 0xC800)] = value;
            }
            0xD000..=0xFFFF if !self.drv.variant.is_perfrman() => {
                self.drv.audio_extra_ram[usize::from(address - 0xD000)] = value;
            }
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
        false
    }
}

impl ArcadeDriver for SlapfghtDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.rom_set
    }

    fn hardware_summary(&self) -> String {
        if self.variant.is_perfrman() {
            "Dual Z80 (4 MHz / 2 MHz), 2x AY-3-8910, 256x240 RGB-444 PROM".to_string()
        } else if self.variant.has_mcu() {
            "Dual Z80 (6 MHz / 3 MHz), MC68705P5 MCU, 2x AY-3-8910, 296x240 RGB-444 PROM"
                .to_string()
        } else {
            "Dual Z80 (6 MHz / 3 MHz), 2x AY-3-8910, 296x240 RGB-444 PROM".to_string()
        }
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.update_inputs(input);

        let speed_pct = u64::from(self.config.cpu_speed_percent.clamp(25, 400));
        let base_main_per_line = self.variant.main_cycles_per_line();
        let audio_per_line = self.variant.audio_cycles_per_line();
        let ay_clock_hz = self.variant.ay_clock_hz();
        let audio_clock_hz = self.variant.audio_clock_hz();
        let nmi_hz = self.variant.sound_nmi_hz();

        // Exact output PCM frame count for this refresh rate (`pixel_clk / (htotal * vtotal)`).
        let pixel_clk_num = if self.variant.is_perfrman() { 16_000_000u64 } else { 6_000_000u64 };
        let pixel_clk_den = if self.variant.is_perfrman() { 3u64 } else { 1u64 };
        let frame_pixels = self.variant.htotal() * u64::from(VTOTAL);
        let sr = u64::from(self.audio_mixer.sample_rate());
        self.audio_sample_accum += sr * frame_pixels * pixel_clk_den;
        let out_frames = (self.audio_sample_accum / pixel_clk_num) as usize;
        self.audio_sample_accum %= pixel_clk_num;

        self.ay_mono_buf.clear();

        let is_getstar_kludge =
            matches!(self.variant, SlapfghtVariant::GetstarB1 | SlapfghtVariant::GetstarB2);

        for line in 0..VTOTAL {
            let entering_vblank = line == VVISIBLE;
            let leaving_vblank = line == 0;
            if leaving_vblank {
                if self.in_vblank {
                    // VBlank falling edge copies live sprite RAM to display buffer.
                    self.spriteram_buf.copy_from_slice(&self.spriteram);
                }
                self.in_vblank = false;
            } else if entering_vblank {
                self.in_vblank = true;
                if self.main_irq_enabled {
                    self.main_irq_pending = true;
                }
            }

            let line_main = (base_main_per_line * speed_pct) / 100;
            for slice in 0..SLICES_PER_LINE {
                let main_slice = ((line_main * (slice + 1)) / SLICES_PER_LINE)
                    - ((line_main * slice) / SLICES_PER_LINE);
                let audio_slice = ((audio_per_line * (slice + 1)) / SLICES_PER_LINE)
                    - ((audio_per_line * slice) / SLICES_PER_LINE);

                // Run Main Z80 slice.
                if main_slice > 0 {
                    let target = self.main_cpu.cycles() + main_slice;
                    let mut cpu = std::mem::replace(&mut self.main_cpu, crate::z80::power_on());
                    if is_getstar_kludge {
                        while cpu.cycles() < target {
                            self.last_main_bc = cpu.bc;
                            self.last_main_de = cpu.de;
                            let mut bus = SlapfghtMainBus { drv: self };
                            cpu.step(&mut bus);
                        }
                    } else {
                        let mut bus = SlapfghtMainBus { drv: self };
                        cpu.run(&mut bus, target);
                    }
                    self.main_cpu = cpu;
                }

                // Catch up MC68705 MCU.
                let main_cyc = self.main_cpu.cycles();
                self.mcu.run_to_z80(main_cyc);
                self.apply_mcu_aux();

                // Run Audio Z80 slice + periodic NMI.
                if audio_slice > 0 {
                    self.nmi_accum += audio_slice * nmi_hz;
                    while self.nmi_accum >= audio_clock_hz {
                        self.nmi_accum -= audio_clock_hz;
                        if !self.sound_reset && self.sound_nmi_enabled {
                            self.audio_cpu.nmi();
                        }
                    }

                    if !self.sound_reset {
                        let target = self.audio_cpu.cycles() + audio_slice;
                        let mut cpu =
                            std::mem::replace(&mut self.audio_cpu, crate::z80::power_on());
                        {
                            let mut bus = SlapfghtAudioBus { drv: self };
                            cpu.run(&mut bus, target);
                        }
                        self.audio_cpu = cpu;
                    }

                    // Advance dual AY-3-8910 clocks in exact lockstep with audio Z80.
                    self.ay_clk_num_accum += audio_slice * ay_clock_hz;
                    let ay_clocks = self.ay_clk_num_accum / audio_clock_hz;
                    self.ay_clk_num_accum %= audio_clock_hz;
                    self.step_ay_clocks(ay_clocks, render_audio);
                }
            }
        }

        if render_video {
            self.render_frame();
        }

        if render_audio {
            self.audio_mixer.begin_frame(out_frames);
            self.audio_mixer.mix_resampled_mono(&self.ay_mono_buf, route(0.25, ssg(5_000.0)));
            self.audio_mixer.finish_frame(false);
        } else {
            self.audio_mixer.begin_frame(0);
            self.audio_mixer.finish_frame(false);
        }

        self.frame_count = self.frame_count.wrapping_add(1);
    }

    fn reset(&mut self) {
        self.main_cpu.reset();
        self.audio_cpu.reset();
        self.mcu.hard_reset();
        self.ay1 = Ym2149::ay38910();
        self.ay2 = Ym2149::ay38910();
        self.ay1.set_port_a(self.in0);
        self.ay1.set_port_b(self.in1);
        self.ay2.set_port_a(self.dsw1);
        self.ay2.set_port_b(self.dsw2);
        self.ay1_addr = 0;
        self.ay2_addr = 0;

        self.work_ram.fill(0);
        self.shared_ram.fill(0);
        self.audio_extra_ram.fill(0);
        self.videoram.fill(0);
        self.colorram.fill(0);
        self.fixvideoram.fill(0);
        self.fixcolorram.fill(0);
        self.spriteram.fill(0);
        self.spriteram_buf.fill(0);

        self.main_bank = 0;
        self.palette_bank = 0;
        self.flip_screen = false;
        self.scrollx_lo = 0;
        self.scrollx_hi = 0;
        self.scrolly = 0;

        self.main_irq_enabled = false;
        self.main_irq_pending = false;
        self.sound_reset = true;
        self.sound_nmi_enabled = false;
        self.in_vblank = false;

        self.tigerhb_cmd = 0;
        self.getstar_status_state = 0;
        self.getstar_cmd = 0;
        self.gs_a = 0;
        self.gs_d = 0;
        self.gs_e = 0;

        self.nmi_accum = 0;
        self.ay_clk_num_accum = 0;
        self.ay_clock_accum = 0;
        self.ay_step_sum = 0.0;
        self.ay_step_count = 0;
        self.dc_prev_in = 0.0;
        self.dc_prev_out = 0.0;
        self.audio_sample_accum = 0;
        self.audio_mixer.reset();
        self.framebuffer.clear([0, 0, 0, 0xFF]);
        self.frame_count = 0;
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame {
            width: self.framebuffer.width(),
            height: self.framebuffer.height(),
            rgba: self.framebuffer.rgba(),
        }
    }

    fn audio_samples(&self) -> &[i16] {
        self.audio_mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.config = *config;
        self.refresh_dips(false);
    }

    fn fast_boot_frames(&self) -> usize {
        if self.variant.is_perfrman() {
            60
        } else if matches!(self.shortname, "slapfigh" | "slapfigha") {
            960
        } else {
            90
        }
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"SLPF", 1, |io, _| {
            self.main_cpu.state(io);
            self.audio_cpu.state(io);
            self.mcu.state(io);
            self.ay1.state(io);
            self.ay2.state(io);
            self.ay1_addr.state(io);
            self.ay2_addr.state(io);

            io.bytes(&mut self.work_ram);
            io.bytes(&mut self.shared_ram);
            io.bytes(&mut self.audio_extra_ram);
            io.bytes(&mut self.videoram);
            io.bytes(&mut self.colorram);
            io.bytes(&mut self.fixvideoram);
            io.bytes(&mut self.fixcolorram);
            io.bytes(&mut self.spriteram);
            io.bytes(&mut self.spriteram_buf);

            self.main_bank.state(io);
            self.palette_bank.state(io);
            self.flip_screen.state(io);
            self.scrollx_lo.state(io);
            self.scrollx_hi.state(io);
            self.scrolly.state(io);

            self.main_irq_enabled.state(io);
            self.main_irq_pending.state(io);
            self.sound_reset.state(io);
            self.sound_nmi_enabled.state(io);
            self.in_vblank.state(io);

            self.tigerhb_cmd.state(io);
            self.getstar_status_state.state(io);
            self.getstar_cmd.state(io);
            self.gs_a.state(io);
            self.gs_d.state(io);
            self.gs_e.state(io);

            self.nmi_accum.state(io);
            self.ay_clk_num_accum.state(io);
            self.ay_clock_accum.state(io);
            self.ay_step_sum.state(io);
            self.ay_step_count.state(io);
            self.dc_prev_in.state(io);
            self.dc_prev_out.state(io);
            self.audio_sample_accum.state(io);
            self.audio_mixer.state(io);
            self.frame_count.state(io);
        });
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.work_ram)
    }
}

/// Factory constructor for `slapfght` arcade boards.
///
/// # Errors
/// Returns an error if required ROM regions are missing.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(SlapfghtDriver::new(rom_set, config)?))
}
