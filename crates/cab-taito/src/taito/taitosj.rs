//! Taito SJ System arcade board driver (`taitosj` and 26 sibling sets).
//!
//! Hardware overview (from audited MAME `mame0289` BSD-3-Clause sources
//! `src/mame/taito/taitosj.cpp`, `taitosj.h`, `taitosj_m.cpp`, `taitosj_v.cpp`,
//! `taitosjsec.h`, `taitosjsec.cpp`):
//! - Main CPU: Zilog Z80 @ 4 MHz (`8 MHz / 2`) with bank-switched `$6000..=$7FFF` ROM.
//! - Audio CPU: Zilog Z80 @ 3 MHz (`12 MHz / 4`) with 36.621 Hz periodic IRQ and
//!   dual-latch NMI (`EPORT1` masked by AY #3 Port B bit 0, plus `EPORT2` semaphore).
//! - Security MCU (protected boards such as `elevator`, `frontlin`, `tinstar`,
//!   `sfposeid`, `kikstart`): Motorola MC68705P5 @ 3 MHz XTAL (750 kHz E-clock) with
//!   bidirectional Z80 latches and direct Z80 memory bus master (`BUSRQ`/`68READ`/`68WRITE`).
//! - Audio: 4x General Instrument AY-3-8910 @ 1.5 MHz (`12 MHz / 8`) plus an 8-bit R-2R
//!   DAC driven by AY #1 Port A with inverted R-ladder volume control on AY #1 Port B.
//! - Video: 256x224 visible (`y = 16..240` of 384x264 raster at 59.1856 Hz), 3 scrollable
//!   32x32 8x8 3bpp character-RAM tilemaps (with per-column Y scroll, or per-line X scroll
//!   on `kikstart`), 24 active 16x16 3bpp sprites, 64-entry 9-bit RGB resistor-weighted
//!   palette RAM, priority PROM, and hardware sprite-sprite / sprite-playfield collision
//!   detection registers (`$D400..=$D403`).

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::levels::{DOUBLE, SSG, half};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer, Palette};
use forge_m6805::{Bus as M6805Bus, Cpu as M6805Cpu, Model as M6805Model, port as m6805_port};
use forge_state::{StateIo, Stateful};
use forge_ym2149::Ym2149;
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

/// Board driver identifier for Taito SJ System hardware.
pub const DRIVER_ID: &str = "taitosj";

/// Native unrotated framebuffer width in pixels.
pub const SCREEN_WIDTH: usize = 256;
/// Native unrotated framebuffer height in pixels.
pub const SCREEN_HEIGHT: usize = 224;

/// Total scanlines per frame (`264`, visible `y = 16..240`, refresh `59.185606 Hz`).
const VTOTAL: u32 = 264;
/// Main Z80 T-states per scanline (`4_000_000 / (59.185606 * 264) = 256` exact).
const MAIN_CYCLES_PER_LINE: u64 = 256;
/// Audio Z80 T-states per scanline (`3_000_000 / (59.185606 * 264) = 192` exact).
const AUDIO_CYCLES_PER_LINE: u64 = 192;
/// MC68705P5 E-clock cycles per scanline (`750_000 / (59.185606 * 264) = 48` exact).
const MCU_CYCLES_PER_LINE: u64 = 48;
/// AY-3-8910 input clocks per scanline (`1_500_000 / (59.185606 * 264) = 96` exact).
const AY_CLOCKS_PER_LINE: u64 = 96;
/// Main Z80 clock in Hz (`8 MHz / 2`).
const MAIN_CLOCK_HZ: u64 = 4_000_000;
/// Audio Z80 periodic IRQ interval (`12 MHz / (2*4*16*16*10*16) = 36.62109375 Hz` -> `81,920` audio cycles).
const AUDIO_IRQ_PERIOD: u64 = 81_920;
/// Number of interleaved CPU sub-slices per scanline (`256 / 8 = 32` main Z80 cycles each).
const SLICES_PER_LINE: u64 = 8;

/// Transparent pen marker used in internal layer and collision bitmaps.
const TRANSPARENT_PEN: u8 = 0x40;

/// Resistor-weighted 3-bit RGB lookup table for `{1000, 470, 270}` ohm DAC ladder.
const RGB_WEIGHTS: [u8; 8] = [0, 37, 79, 117, 138, 176, 218, 255];

/// Per-game board profile capturing protection, memory map, and input polarity variations.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct GameProfile {
    has_mcu: bool,
    is_kikstart: bool,
    is_spacecr: bool,
    is_alpine: bool,
    is_alpinea: bool,
    is_junglehbr: bool,
    is_dual_stick: bool,
    in2_coin_active_high: bool,
    in3_service_active_high: bool,
    dsw1_default: u8,
    dsw3_default: u8,
}

impl GameProfile {
    fn from_shortname(name: &str, has_mcu_region: bool) -> Self {
        let is_kikstart = name == "kikstart";
        let is_spacecr = name == "spacecr";
        let is_alpine = name == "alpine";
        let is_alpinea = name == "alpinea";
        let is_junglehbr = name == "junglehbr";
        let is_dual_stick = matches!(
            name,
            "wwestern" | "wwestern1" | "frontlin" | "frontlina" | "tinstar" | "tinstara"
        );
        let in2_coin_active_high =
            matches!(name, "alpine" | "alpinea" | "bioatack" | "adcanoe" | "kikstart");
        let in3_service_active_high =
            !matches!(name, "spacecr" | "alpine" | "alpinea" | "timetunl" | "bioatack");

        let dsw1_default = match name {
            "spaceskr" | "spacecr" | "alpine" | "alpinea" => 0xFF,
            "junglek" | "junglekas" | "junglekj2" | "junglekj2a" | "jungleh" | "junglehbr"
            | "piratpet" | "jungleby" | "timetunl" | "tinstar" | "tinstara" | "waterski"
            | "bioatack" => 0x3F,
            _ => 0x7F,
        };
        let dsw3_default = if is_kikstart { 0x7F } else { 0xFF };

        Self {
            has_mcu: has_mcu_region,
            is_kikstart,
            is_spacecr,
            is_alpine,
            is_alpinea,
            is_junglehbr,
            is_dual_stick,
            in2_coin_active_high,
            in3_service_active_high,
            dsw1_default,
            dsw3_default,
        }
    }
}

/// Taito SJ MC68705P5 security MCU state (`taitosjsec.cpp`).
#[derive(Clone, Debug)]
struct SjSecurityMcu {
    cpu: M6805Cpu,
    rom: [u8; 0x800],
    enabled: bool,
    /// Latched 16-bit Z80 bus address (low byte via PB6 `LAL`, high byte via PB7 `UAL`).
    addr: u16,
    /// Data written by MCU for Z80 (`ZLREAD`).
    mcu_data: u8,
    /// Data written by Z80 for MCU (`ZLWRITE`).
    host_data: u8,
    /// Buffered byte read from Z80 memory via `68READ`.
    read_data: u8,
    /// `true` when Z80 has accepted the previous byte from MCU.
    zaccept: bool,
    /// `true` when Z80 has written a byte ready for MCU (also drives `/INT` in `LATCH` mode).
    zready: bool,
    /// Last value driven on Port A by MCU.
    pa_val: u8,
    /// Last value driven on Port B by MCU.
    pb_val: u8,
    /// Z80 bus request / acknowledge flags.
    busrq: bool,
    busak: bool,
}

impl SjSecurityMcu {
    fn new(rom_opt: Option<&[u8]>) -> Self {
        let mut rom = [0xFFu8; 0x800];
        let enabled = if let Some(src) = rom_opt {
            let len = src.len().min(0x800);
            rom[..len].copy_from_slice(&src[..len]);
            src.iter().any(|&b| b != 0x00 && b != 0xFF)
        } else {
            false
        };
        Self {
            cpu: M6805Cpu::new(M6805Model::Mc68705P3),
            rom,
            enabled,
            addr: 0xFFFF,
            mcu_data: 0xFF,
            host_data: 0xFF,
            read_data: 0xFF,
            zaccept: true,
            zready: false,
            pa_val: 0xFF,
            pb_val: 0xFF,
            busrq: false,
            busak: false,
        }
    }

    #[inline]
    fn get_bus_val(&self) -> u8 {
        let from_host = if (self.pb_val & 0x02) == 0 { self.host_data } else { 0xFF };
        let from_mem = if self.busak && (self.pb_val & 0x20) == 0 { self.read_data } else { 0xFF };
        from_host & self.pa_val & from_mem
    }

    #[inline]
    fn host_status_r(&self) -> u8 {
        0xFC | if self.zaccept { 0x00 } else { 0x02 } | if self.zready { 0x00 } else { 0x01 }
    }

    #[inline]
    fn host_data_r(&mut self) -> u8 {
        self.zaccept = true;
        self.mcu_data
    }

    #[inline]
    fn host_data_w(&mut self, data: u8) {
        self.host_data = data;
        self.zready = true;
    }
}

impl Stateful for SjSecurityMcu {
    fn state(&mut self, io: &mut StateIo) {
        self.cpu.state(io);
        self.enabled.state(io);
        self.addr.state(io);
        self.mcu_data.state(io);
        self.host_data.state(io);
        self.read_data.state(io);
        self.zaccept.state(io);
        self.zready.state(io);
        self.pa_val.state(io);
        self.pb_val.state(io);
        self.busrq.state(io);
        self.busak.state(io);
    }
}

/// Complete Taito SJ System arcade board state.
pub struct TaitoSjBoard {
    rom_set: &'static RomSetDesc,
    profile: GameProfile,
    config: DriverConfig,
    input: FrameInput,

    /// Main Z80 program ROM (72 KiB: `$0000..$7FFF` + `$E000..$FFFF` + `$10000..$11FFF` bank 1).
    main_rom: Vec<u8>,
    /// Audio Z80 program ROM (64 KiB).
    audio_rom: Vec<u8>,
    /// Runtime-readable GFX ROM (`0x8000` bytes accessed via `$D404` / `$D509..$D50A`).
    gfx_rom: Vec<u8>,
    /// Precomputed layer priority draw order (`[priority_reg & 0x1F][back..front]`).
    draw_order: [[u8; 4]; 32],

    /// Main Z80 @ 4 MHz.
    main_cpu: Z80Cpu,
    /// Audio Z80 @ 3 MHz.
    audio_cpu: Z80Cpu,
    /// Optional MC68705P5 security MCU @ 750 kHz E-clock.
    mcu: SjSecurityMcu,
    /// Four AY-3-8910 PSGs @ 1.5 MHz (`ay[0]` on main CPU, `ay[1..4]` on audio CPU).
    ay: [Ym2149; 4],
    ay_addr: [u8; 4],

    /// Main Z80 work RAM (`$8000..=$87FF`, 2 KiB).
    main_ram: [u8; 0x800],
    /// Extra work RAM (`$C000..=$C3FF`, 1 KiB).
    extra_ram: [u8; 0x400],
    /// Character generator RAM (`$9000..=$BFFF`, 12 KiB = 2 banks of 6 KiB).
    char_ram: [u8; 0x3000],
    /// Three 32x32 tilemap RAMs (`$C400`, `$C800`, `$CC00`).
    video_ram: [[u8; 0x400]; 3],
    /// Per-column Y scroll RAM (`$D000..=$D05F`, plus scratch `$D060..=$D0FF`).
    col_scroll_ram: [u8; 0x100],
    /// Sprite RAM (`$D100..=$D1FF`, two 128-byte pages).
    sprite_ram: [u8; 0x100],
    /// Palette RAM (`$D200..=$D27F`, 64 colors x 2 bytes).
    palette_ram: [u8; 0x80],
    /// Kick Start horizontal per-scanline scroll RAM (`$D800..=$DFFF`, 2 KiB).
    kikstart_scroll_ram: [u8; 0x800],
    /// Audio Z80 work RAM (`$4000..=$43FF`, 1 KiB).
    audio_ram: [u8; 0x400],

    /// Video control registers.
    scroll: [u8; 6],
    color_bank: [u8; 2],
    video_mode: u8,
    video_priority: u8,
    collision_reg: [u8; 4],
    gfx_pointer: u16,

    /// Main ROM bank (`0` or `1`) and audio mute gate (`$D50E` bit 1).
    main_rom_bank: u8,
    sound_enable: bool,

    /// Inter-CPU audio communication latches and NMI state.
    sound_latch_data: u8,
    sound_latch_flag: bool,
    sound_semaphore2: bool,
    sound_nmi_enable: bool,
    sound_nmi_prev: bool,
    sound_nmi_pending: bool,
    input_port_4_f0: u8,

    /// DAC output byte (AY #1 Port A) and inverted ladder volume (AY #1 Port B).
    dac_data: u8,
    dac_vol: u8,

    /// Board-specific protection and gear state.
    spacecr_prot_value: u8,
    protection_value: u8,
    kikstart_gears: [u8; 2],

    /// Interrupt flags and periodic audio IRQ cycle counter.
    main_irq_pending: bool,
    audio_irq_pending: bool,
    audio_irq_accum: u64,

    /// Audio sample rate conversion state.
    ay_clock_accum: u64,
    audio_sample_accum: u64,
    mono_scratch: Vec<i16>,
    audio_mixer: AudioMixer,

    /// Working buffers for palette, layers, collision detection, and output RGBA8888 frame.
    palette: Palette,
    layer_buf: [[u8; 256 * 256]; 3],
    coll_layer_buf: [[u8; 256 * 256]; 3],
    index_screen: [u8; 256 * 256],
    framebuffer: Framebuffer,
    frame_count: u64,
}

impl TaitoSjBoard {
    /// Constructs a new [`TaitoSjBoard`] from a loaded ROM set and configuration.
    ///
    /// # Errors
    /// Returns an error if required ROM regions (`maincpu`, `audiocpu`, `gfx`) are missing.
    pub fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let shortname = rom_set.desc.shortname;
        let main_src = rom_set
            .region("maincpu")
            .ok_or_else(|| format!("taitosj: missing required 'maincpu' region for {shortname}"))?;
        let audio_src = rom_set.region("audiocpu").ok_or_else(|| {
            format!("taitosj: missing required 'audiocpu' region for {shortname}")
        })?;
        let gfx_src = rom_set
            .region("gfx")
            .ok_or_else(|| format!("taitosj: missing required 'gfx' region for {shortname}"))?;

        let mut main_rom = vec![0u8; main_src.len().max(0x12000)];
        main_rom[..main_src.len()].copy_from_slice(main_src);

        let mut audio_rom = vec![0u8; audio_src.len().max(0x10000)];
        audio_rom[..audio_src.len()].copy_from_slice(audio_src);

        let mut gfx_rom = vec![0u8; gfx_src.len().max(0x8000)];
        gfx_rom[..gfx_src.len()].copy_from_slice(gfx_src);

        let proms = rom_set.region("proms").unwrap_or(&[]);
        let draw_order = compute_draw_order(proms);

        let mcu_opt = rom_set.region("bmcu:mcu").or_else(|| rom_set.region("mcu"));
        let mcu = SjSecurityMcu::new(mcu_opt);
        let profile = GameProfile::from_shortname(shortname, mcu.enabled);

        let mut board = Self {
            rom_set: rom_set.desc,
            profile,
            config: *config,
            input: FrameInput::default(),
            main_rom,
            audio_rom,
            gfx_rom,
            draw_order,
            main_cpu: crate::z80::power_on(),
            audio_cpu: crate::z80::power_on(),
            mcu,
            ay: std::array::from_fn(|_| Ym2149::ay38910()),
            ay_addr: [0; 4],
            main_ram: [0; 0x800],
            extra_ram: [0; 0x400],
            char_ram: [0; 0x3000],
            video_ram: [[0; 0x400]; 3],
            col_scroll_ram: [0; 0x100],
            sprite_ram: [0; 0x100],
            palette_ram: [0; 0x80],
            kikstart_scroll_ram: [0; 0x800],
            audio_ram: [0; 0x400],
            scroll: [0; 6],
            color_bank: [0; 2],
            video_mode: 0,
            video_priority: 0,
            collision_reg: [0; 4],
            gfx_pointer: 0,
            main_rom_bank: 0,
            sound_enable: false,
            sound_latch_data: 0,
            sound_latch_flag: false,
            sound_semaphore2: false,
            sound_nmi_enable: false,
            sound_nmi_prev: false,
            sound_nmi_pending: false,
            input_port_4_f0: 0,
            dac_data: 0x80,
            dac_vol: 0,
            spacecr_prot_value: 0,
            protection_value: 0,
            kikstart_gears: [0x01, 0x01],
            main_irq_pending: false,
            audio_irq_pending: false,
            audio_irq_accum: 0,
            ay_clock_accum: 0,
            audio_sample_accum: 0,
            mono_scratch: Vec::with_capacity(1024),
            audio_mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            palette: Palette::new(64),
            layer_buf: [[TRANSPARENT_PEN; 256 * 256]; 3],
            coll_layer_buf: [[TRANSPARENT_PEN; 256 * 256]; 3],
            index_screen: [0; 256 * 256],
            framebuffer: Framebuffer::new(SCREEN_WIDTH as u32, SCREEN_HEIGHT as u32),
            frame_count: 0,
        };
        board.reset();
        Ok(board)
    }

    fn reset_mcu(&mut self) {
        self.mcu.addr = 0xFFFF;
        self.mcu.mcu_data = 0xFF;
        self.mcu.host_data = 0xFF;
        self.mcu.read_data = 0xFF;
        self.mcu.zaccept = true;
        self.mcu.zready = false;
        self.mcu.pa_val = 0xFF;
        self.mcu.pb_val = 0xFF;
        self.mcu.busrq = false;
        self.mcu.busak = false;
        self.mcu.cpu = M6805Cpu::new(M6805Model::Mc68705P3);
        if self.mcu.enabled {
            let mut cpu =
                std::mem::replace(&mut self.mcu.cpu, M6805Cpu::new(M6805Model::Mc68705P3));
            {
                let mut bus = SjMcuBus { board: self };
                cpu.reset(&mut bus);
            }
            self.mcu.cpu = cpu;
        }
    }

    fn update_sound_nmi(&mut self) {
        let level = (self.sound_latch_flag && self.sound_nmi_enable) || self.sound_semaphore2;
        if level && !self.sound_nmi_prev {
            self.sound_nmi_pending = true;
        }
        self.sound_nmi_prev = level;
    }

    fn read_in0(&self) -> u8 {
        if self.profile.is_alpine || self.profile.is_alpinea {
            // Alpine puts P2 on IN0 and P1 on IN1.
            return Self::pack_pad(self.input.pads[1]);
        }
        Self::pack_pad(self.input.pads[0])
    }

    fn read_in1(&self) -> u8 {
        if self.profile.is_alpine || self.profile.is_alpinea {
            return Self::pack_pad(self.input.pads[0]);
        }
        Self::pack_pad(self.input.pads[1])
    }

    fn pack_pad(pad: ArcadePad) -> u8 {
        let mut v = 0xFFu8;
        if pad.has(ArcadePad::LEFT) {
            v &= !0x01;
        }
        if pad.has(ArcadePad::RIGHT) {
            v &= !0x02;
        }
        if pad.has(ArcadePad::DOWN) {
            v &= !0x04;
        }
        if pad.has(ArcadePad::UP) {
            v &= !0x08;
        }
        if pad.has(ArcadePad::BTN1) {
            v &= !0x10;
        }
        if pad.has(ArcadePad::BTN2) {
            v &= !0x20;
        }
        v
    }

    fn read_in2(&self) -> u8 {
        let p1 = self.input.pads[0];
        let p2 = self.input.pads[1];
        if self.profile.is_alpine || self.profile.is_alpinea {
            // Alpine: bit 0 = COIN2 (active high), bits 1..4 = protection, bit 5 = COIN1 (active high),
            // bits 6..7 = START1/START2 (active low).
            let mut v = 0xC0u8;
            if p2.has(ArcadePad::COIN) {
                v |= 0x01;
            }
            if p1.has(ArcadePad::COIN) {
                v |= 0x20;
            }
            if p1.has(ArcadePad::START) {
                v &= !0x40;
            }
            if p2.has(ArcadePad::START) {
                v &= !0x80;
            }
            return v | self.protection_value;
        }

        let mut v = if self.profile.in2_coin_active_high { 0xCFu8 } else { 0xFFu8 };
        if self.profile.in2_coin_active_high {
            if p2.has(ArcadePad::COIN) {
                v |= 0x10;
            }
            if p1.has(ArcadePad::COIN) {
                v |= 0x20;
            }
        } else {
            if p2.has(ArcadePad::COIN) {
                v &= !0x10;
            }
            if p1.has(ArcadePad::COIN) {
                v &= !0x20;
            }
        }
        if p1.has(ArcadePad::START) {
            v &= !0x40;
        }
        if p2.has(ArcadePad::START) {
            v &= !0x80;
        }
        v
    }

    fn read_in3(&mut self) -> u8 {
        let p1 = self.input.pads[0];
        let mut v = if self.profile.in3_service_active_high { 0xEFu8 } else { 0xFFu8 };
        if self.profile.is_dual_stick {
            // Wild Western / Front Line / Tin Star left-stick directions on IN3 bits 0..3.
            if p1.has(ArcadePad::LEFT) {
                v &= !0x01;
            }
            if p1.has(ArcadePad::RIGHT) {
                v &= !0x02;
            }
            if p1.has(ArcadePad::DOWN) {
                v &= !0x04;
            }
            if p1.has(ArcadePad::UP) {
                v &= !0x08;
            }
        } else if self.profile.is_kikstart {
            if p1.has(ArcadePad::BTN2) {
                self.kikstart_gears[0] = 0x02;
            }
            if p1.has(ArcadePad::BTN3) {
                self.kikstart_gears[0] = 0x03;
            }
            if p1.has(ArcadePad::BTN4) {
                self.kikstart_gears[0] = 0x01;
            }
            v = (v & 0xFC) | (self.kikstart_gears[0] & 0x03);
        }
        if p1.has(ArcadePad::SERVICE) {
            if self.profile.in3_service_active_high {
                v |= 0x10;
            } else {
                v &= !0x10;
            }
        }
        v
    }

    fn read_in4(&self) -> u8 {
        let mut lo = 0x0Fu8;
        if self.profile.is_dual_stick {
            let p2 = self.input.pads[1];
            if p2.has(ArcadePad::LEFT) {
                lo &= !0x01;
            }
            if p2.has(ArcadePad::RIGHT) {
                lo &= !0x02;
            }
            if p2.has(ArcadePad::DOWN) {
                lo &= !0x04;
            }
            if p2.has(ArcadePad::UP) {
                lo &= !0x08;
            }
        }
        lo | ((self.input_port_4_f0 & 0x0F) << 4)
    }

    fn read_dsw1(&self) -> u8 {
        if self.input.dip_a != 0 {
            return self.input.dip_a;
        }
        if self.config.dip_a != 0 {
            return self.config.dip_a;
        }
        let mut v = self.profile.dsw1_default;
        if self.config.free_play {
            v &= !0x04;
        }
        if self.input.service_active || self.input.pads[0].has(ArcadePad::TEST) {
            v &= !0x20;
        }
        v
    }

    fn read_dsw2(&self) -> u8 {
        if self.input.dip_b != 0 {
            return self.input.dip_b;
        }
        if self.config.dip_b != 0 {
            return self.config.dip_b;
        }
        0x00 // 1C/1C on both Coin A and Coin B
    }

    fn read_dsw3(&self) -> u8 {
        let mut v = self.profile.dsw3_default;
        if matches!(self.rom_set.shortname, "elevator" | "elevatora" | "elevatorb") {
            match self.config.difficulty {
                Difficulty::Easiest => v = (v & !0x03) | 0x03,
                Difficulty::Easy => v = (v & !0x03) | 0x02,
                Difficulty::Normal => v = (v & !0x03) | 0x01,
                Difficulty::Hard | Difficulty::Hardest => v &= !0x03,
                Difficulty::Default => {}
            }
        }
        v
    }

    fn bankswitch_w(&mut self, data: u8) {
        self.sound_enable = (data & 0x02) != 0;
        self.main_rom_bank = (data >> 7) & 0x01;
        if self.profile.is_alpinea {
            self.protection_value = data >> 2;
        }
    }

    fn alpine_protection_w(&mut self, data: u8) {
        self.protection_value = match data {
            0x05 | 0x1D => 0x18,
            0x07 | 0x0C | 0x0F => 0x00,
            0x16 => 0x08,
            _ => data,
        };
    }

    fn gfxrom_r(&mut self) -> u8 {
        let offs = usize::from(self.gfx_pointer);
        let ret = if offs < 0x8000 { self.gfx_rom[offs] } else { 0x00 };
        self.gfx_pointer = self.gfx_pointer.wrapping_add(1);
        ret
    }

    fn sync_mcu_to_main(&mut self, main_at: u64) {
        if !self.mcu.enabled {
            return;
        }
        // Main Z80 = 4 MHz, MCU E-clock = 750 kHz -> ratio 3 / 16.
        let target = (main_at * 3) / 16;
        if self.mcu.cpu.cycles() >= target {
            return;
        }
        let mut cpu = std::mem::replace(&mut self.mcu.cpu, M6805Cpu::new(M6805Model::Mc68705P3));
        {
            let mut bus = SjMcuBus { board: self };
            cpu.run(&mut bus, target);
        }
        self.mcu.cpu = cpu;
    }

    fn main_read(&mut self, addr: u16, at: u64, from_mcu: bool) -> u8 {
        match addr {
            0x0000..=0x5FFF => self.main_rom[usize::from(addr)],
            0x6000..=0x7FFF => {
                let base = if self.main_rom_bank != 0 { 0x10000 } else { 0x6000 };
                self.main_rom[base + usize::from(addr - 0x6000)]
            }
            0x8000..=0x87FF => self.main_ram[usize::from(addr - 0x8000)],
            0x8800..=0x8FFF => {
                // Kick Start maps only 0x8800-0x8801 here; the rest reads 0 (MAME
                // `kikstart_main_map`: 0x8802 `noprw`, no high unmap value). Its program waits
                // while 0x8802 bit 0 is set.
                if self.profile.is_kikstart && addr >= 0x8802 {
                    return 0x00;
                }
                if self.mcu.enabled {
                    if !from_mcu {
                        self.sync_mcu_to_main(at);
                    }
                    if (addr & 1) != 0 { self.mcu.host_status_r() } else { self.mcu.host_data_r() }
                } else if (addr & 1) != 0 {
                    0xFF
                } else {
                    0x00
                }
            }
            0x9000..=0xBFFF => self.char_ram[usize::from(addr - 0x9000)],
            0xC000..=0xC3FF => self.extra_ram[usize::from(addr - 0xC000)],
            0xC400..=0xC7FF => self.video_ram[0][usize::from(addr - 0xC400)],
            0xC800..=0xCBFF => self.video_ram[1][usize::from(addr - 0xC800)],
            0xCC00..=0xCFFF => self.video_ram[2][usize::from(addr - 0xCC00)],
            0xD000..=0xD0FF => self.col_scroll_ram[usize::from(addr - 0xD000)],
            0xD100..=0xD1FF => self.sprite_ram[usize::from(addr - 0xD100)],
            0xD200..=0xD2FF => self.palette_ram[usize::from(addr & 0x7F)],
            0xD400..=0xD4FF => {
                if self.profile.is_spacecr && addr == 0xD48B {
                    self.spacecr_prot_value ^= 0xFF;
                    return self.spacecr_prot_value;
                }
                match addr & 0x0F {
                    0x00..=0x03 => self.collision_reg[usize::from(addr & 0x03)],
                    0x04..=0x07 => self.gfxrom_r(),
                    0x08 => self.read_in0(),
                    0x09 => self.read_in1(),
                    0x0A => self.read_dsw1(),
                    0x0B => self.read_in2(),
                    0x0C => self.read_in3(),
                    0x0D => self.read_in4(),
                    0x0F => {
                        let dsw2 = self.read_dsw2();
                        let dsw3 = self.read_dsw3();
                        self.ay[0].set_port_a(dsw2);
                        self.ay[0].set_port_b(dsw3);
                        self.ay[0].read(self.ay_addr[0])
                    }
                    _ => 0xFF,
                }
            }
            0xD800..=0xDFFF if self.profile.is_kikstart => {
                self.kikstart_scroll_ram[usize::from(addr - 0xD800)]
            }
            0xE000..=0xFFFF => self.main_rom[usize::from(addr)],
            _ => 0xFF,
        }
    }

    fn main_write(&mut self, addr: u16, val: u8, at: u64, from_mcu: bool) {
        match addr {
            0x8000..=0x87FF => self.main_ram[usize::from(addr - 0x8000)] = val,
            0x8800..=0x8FFF => {
                if self.profile.is_kikstart && (0x8A00..=0x8A5F).contains(&addr) {
                    self.col_scroll_ram[usize::from(addr - 0x8A00)] = val;
                    return;
                }
                if self.mcu.enabled
                    && (addr & 1) == 0
                    && (!self.profile.is_kikstart || addr == 0x8800)
                {
                    if !from_mcu {
                        self.sync_mcu_to_main(at);
                    }
                    self.mcu.host_data_w(val);
                }
            }
            0x9000..=0xBFFF => {
                let data = if self.profile.is_junglehbr { val ^ 0xFC } else { val };
                self.char_ram[usize::from(addr - 0x9000)] = data;
            }
            0xC000..=0xC3FF => self.extra_ram[usize::from(addr - 0xC000)] = val,
            0xC400..=0xC7FF => self.video_ram[0][usize::from(addr - 0xC400)] = val,
            0xC800..=0xCBFF => self.video_ram[1][usize::from(addr - 0xC800)] = val,
            0xCC00..=0xCFFF => self.video_ram[2][usize::from(addr - 0xCC00)] = val,
            0xD000..=0xD0FF => {
                if self.profile.is_kikstart {
                    match addr {
                        0xD000..=0xD001 => self.color_bank[usize::from(addr - 0xD000)] = val,
                        0xD002..=0xD007 => self.scroll[usize::from(addr - 0xD002)] = val,
                        _ => {}
                    }
                } else {
                    self.col_scroll_ram[usize::from(addr - 0xD000)] = val;
                }
            }
            0xD100..=0xD1FF => self.sprite_ram[usize::from(addr - 0xD100)] = val,
            0xD200..=0xD2FF => self.palette_ram[usize::from(addr & 0x7F)] = val,
            0xD300..=0xD3FF => self.video_priority = val,
            0xD400..=0xD4FF => match addr & 0x0F {
                0x0E => self.ay_addr[0] = val & 0x0F,
                0x0F => self.ay[0].write(self.ay_addr[0], val),
                _ => {}
            },
            0xD500..=0xD5FF => match addr & 0x0F {
                0x00..=0x05 if !self.profile.is_kikstart => {
                    self.scroll[usize::from(addr & 0x0F)] = val;
                }
                0x06..=0x07 if !self.profile.is_kikstart => {
                    self.color_bank[usize::from((addr & 0x0F) - 6)] = val;
                }
                0x08 => self.collision_reg = [0; 4],
                0x09 => self.gfx_pointer = (self.gfx_pointer & 0xFF00) | u16::from(val),
                0x0A => self.gfx_pointer = (self.gfx_pointer & 0x00FF) | (u16::from(val) << 8),
                0x0B => {
                    self.sound_latch_data = val;
                    self.sound_latch_flag = true;
                    self.update_sound_nmi();
                }
                0x0C => {
                    self.sound_semaphore2 = (val & 0x01) != 0;
                    self.update_sound_nmi();
                }
                0x0D => {
                    // Watchdog reset.
                }
                0x0E => self.bankswitch_w(val),
                0x0F if self.profile.is_alpine => self.alpine_protection_w(val),
                _ => {}
            },
            0xD600..=0xD6FF => self.video_mode = val,
            0xD800..=0xDFFF if self.profile.is_kikstart => {
                self.kikstart_scroll_ram[usize::from(addr - 0xD800)] = val;
            }
            _ => {}
        }
    }

    fn audio_read(&mut self, addr: u16) -> u8 {
        match addr {
            0x0000..=0x3FFF => self.audio_rom[usize::from(addr)],
            0x4000..=0x43FF => self.audio_ram[usize::from(addr - 0x4000)],
            0x4800..=0x4FFF => match addr & 0x07 {
                1 => self.ay[1].read(self.ay_addr[1]),
                3 => self.ay[2].read(self.ay_addr[2]),
                5 | 7 => self.ay[3].read(self.ay_addr[3]),
                _ => 0xFF,
            },
            0x5000..=0x57FF => match addr & 0x03 {
                0 => {
                    self.sound_latch_flag = false;
                    self.update_sound_nmi();
                    self.sound_latch_data
                }
                1 => {
                    (if self.sound_latch_flag { 8 } else { 0 })
                        | (if self.sound_semaphore2 { 4 } else { 0 })
                        | 3
                }
                _ => 0xFF,
            },
            0xE000..=0xEFFF => self.audio_rom[usize::from(addr)],
            _ => 0xFF,
        }
    }

    fn audio_write(&mut self, addr: u16, val: u8) {
        match addr {
            0x4000..=0x43FF => self.audio_ram[usize::from(addr - 0x4000)] = val,
            0x4800..=0x4FFF => match addr & 0x07 {
                0 => self.ay_addr[1] = val & 0x0F,
                1 => {
                    let reg = self.ay_addr[1];
                    self.ay[1].write(reg, val);
                    if reg == 14 {
                        self.dac_data = val;
                    } else if reg == 15 {
                        self.dac_vol = val ^ 0xFF;
                    }
                }
                2 => self.ay_addr[2] = val & 0x0F,
                3 => {
                    let reg = self.ay_addr[2];
                    self.ay[2].write(reg, val);
                    if reg == 14 {
                        self.input_port_4_f0 = val >> 4;
                    }
                }
                4 | 6 => self.ay_addr[3] = val & 0x0F,
                5 | 7 => {
                    let reg = self.ay_addr[3];
                    self.ay[3].write(reg, val);
                    if reg == 15 {
                        self.sound_nmi_enable = (val & 0x01) == 0;
                        self.update_sound_nmi();
                    }
                }
                _ => {}
            },
            0x5000..=0x57FF => match addr & 0x03 {
                0 => self.sound_latch_data &= 0x7F,
                1 => {
                    self.sound_semaphore2 = false;
                    self.update_sound_nmi();
                }
                _ => {}
            },
            _ => {}
        }
    }

    #[inline]
    fn read_char_pen(&self, bank: usize, code: usize, px: usize, py: usize) -> u8 {
        let base = bank * 0x1800 + code * 8 + py;
        let b0 = self.char_ram[base];
        let b1 = self.char_ram[base + 0x0800];
        let b2 = self.char_ram[base + 0x1000];
        (((b2 >> px) & 1) << 2) | (((b1 >> px) & 1) << 1) | ((b0 >> px) & 1)
    }

    #[inline]
    fn read_sprite_pen(&self, bank: usize, code: usize, px: usize, py: usize) -> u8 {
        let quad = ((py & 8) << 1) | (px & 8);
        let byte_off = quad + (py & 7);
        let bit = px & 7;
        let base = bank * 0x1800 + code * 32 + byte_off;
        let b0 = self.char_ram[base];
        let b1 = self.char_ram[base + 0x0800];
        let b2 = self.char_ram[base + 0x1000];
        (((b2 >> bit) & 1) << 2) | (((b1 >> bit) & 1) << 1) | ((b0 >> bit) & 1)
    }

    fn update_palette(&mut self) {
        for i in 0..64 {
            let hi = self.palette_ram[i * 2];
            let lo = self.palette_ram[i * 2 + 1];

            let r_idx = (((!hi) & 1) << 2) | (((!lo) >> 6) & 3);
            let g_idx = ((!lo) >> 3) & 7;
            let b_idx = (!lo) & 7;

            self.palette.set_rgb(
                i,
                RGB_WEIGHTS[usize::from(r_idx)],
                RGB_WEIGHTS[usize::from(g_idx)],
                RGB_WEIGHTS[usize::from(b_idx)],
            );
        }
    }

    #[inline]
    fn sprite_page_offset(&self) -> usize {
        if (self.video_mode & 0x04) != 0 { 0x80 } else { 0x00 }
    }

    #[inline]
    fn get_sprite_xy(&self, which: usize) -> Option<(u8, u8)> {
        let offs = self.sprite_page_offset() + which * 4;
        let sx = self.sprite_ram[offs].wrapping_sub(1);
        let sy = 240u8.wrapping_sub(self.sprite_ram[offs + 1]);
        if sy < 240 { Some((sx, sy)) } else { None }
    }

    fn render_layers(&mut self) {
        let flip_x = (self.video_mode & 0x01) != 0;
        let flip_y = (self.video_mode & 0x02) != 0;
        let banks = [
            usize::from((self.color_bank[0] & 0x08) != 0),
            usize::from((self.color_bank[0] & 0x80) != 0),
            usize::from((self.color_bank[1] & 0x08) != 0),
        ];
        let colors = [
            (self.color_bank[0] & 0x07) << 3,
            ((self.color_bank[0] >> 4) & 0x07) << 3,
            (self.color_bank[1] & 0x07) << 3,
        ];

        for layer in 0..3 {
            self.layer_buf[layer].fill(TRANSPARENT_PEN);
            let bank = banks[layer];
            let color_base = colors[layer];

            for offs in 0..0x400 {
                let mut tx = offs & 31;
                let mut ty = offs >> 5;
                if flip_x {
                    tx = 31 - tx;
                }
                if flip_y {
                    ty = 31 - ty;
                }
                let code = usize::from(self.video_ram[layer][offs]);
                for py in 0..8 {
                    let src_y = if flip_y { 7 - py } else { py };
                    let dst_row = (ty * 8 + py) * 256 + tx * 8;
                    for px in 0..8 {
                        let src_x = if flip_x { 7 - px } else { px };
                        let pen = self.read_char_pen(bank, code, src_x, src_y);
                        if pen != 0 {
                            self.layer_buf[layer][dst_row + px] = color_base | pen;
                        }
                    }
                }
            }
        }
    }

    fn copy_layer_standard(&mut self, which: usize, active_sprites: &[(usize, i32, i32)]) {
        const LAYER_ENABLE: [u8; 3] = [0x10, 0x20, 0x40];
        const FUDGE1: [i32; 3] = [3, 1, -1];
        const FUDGE2: [i32; 3] = [8, 10, 12];

        if (self.video_mode & LAYER_ENABLE[which]) == 0 {
            return;
        }
        let flip_x = (self.video_mode & 0x01) != 0;
        let flip_y = (self.video_mode & 0x02) != 0;

        let raw_sx = i32::from(self.scroll[2 * which]);
        let scrollx = if flip_x {
            (raw_sx & 0xF8) + ((raw_sx + FUDGE1[which]) & 7) + FUDGE2[which]
        } else {
            -(raw_sx & 0xF8) + ((raw_sx + FUDGE1[which]) & 7) + FUDGE2[which]
        };

        let mut scrolly = [0i32; 32];
        let base_sy = i32::from(self.scroll[2 * which + 1]);
        for i in 0..32 {
            let col = i32::from(self.col_scroll_ram[32 * which + i]);
            if flip_y {
                scrolly[31 - i] = col + base_sy;
            } else {
                scrolly[i] = -col - base_sy;
            }
        }

        // Composite visible area y = 16..240 onto index_screen.
        for y in 16..240i32 {
            let dst_row = (y as usize) * 256;
            for x in 0..256i32 {
                let sy = scrolly[(x as usize) >> 3];
                let src_x = (x - scrollx).rem_euclid(256) as usize;
                let src_y = (y - sy).rem_euclid(256) as usize;
                let pix = self.layer_buf[which][src_y * 256 + src_x];
                if pix != TRANSPARENT_PEN {
                    self.index_screen[dst_row + (x as usize)] = pix;
                }
            }
        }

        // Fill collision bitmap only for active sprite bounding boxes.
        for &(_, min_x, min_y) in active_sprites {
            let x0 = min_x.max(0);
            let y0 = min_y.max(0);
            let x1 = (min_x + 16).min(256);
            let y1 = (min_y + 16).min(256);
            for y in y0..y1 {
                let dst_row = (y as usize) * 256;
                for x in x0..x1 {
                    let sy = scrolly[(x as usize) >> 3];
                    let src_x = (x - scrollx).rem_euclid(256) as usize;
                    let src_y = (y - sy).rem_euclid(256) as usize;
                    self.coll_layer_buf[which][dst_row + (x as usize)] =
                        self.layer_buf[which][src_y * 256 + src_x];
                }
            }
        }
    }

    fn copy_layer_kikstart(&mut self, which: usize, active_sprites: &[(usize, i32, i32)]) {
        const LAYER_ENABLE: [u8; 3] = [0x10, 0x20, 0x40];
        if (self.video_mode & LAYER_ENABLE[which]) == 0 {
            return;
        }
        let flip_y = (self.video_mode & 0x02) != 0;
        let mut scrollx = [0i32; 256];
        let s_reg = i32::from(self.scroll[2 * which]);
        for i in 1..256usize {
            if flip_y {
                scrollx[256 - i] = match which {
                    0 => 0,
                    1 => i32::from(self.kikstart_scroll_ram[i]) + ((s_reg + 0x0A) & 0xFF),
                    _ => i32::from(self.kikstart_scroll_ram[0x100 + i]) + ((s_reg + 0x0C) & 0xFF),
                };
            } else {
                scrollx[i] = match which {
                    0 => 0,
                    1 => {
                        0xFF - i32::from(self.kikstart_scroll_ram[i - 1]) - ((s_reg - 0x10) & 0xFF)
                    }
                    _ => {
                        0xFF - i32::from(self.kikstart_scroll_ram[0x100 + i - 1])
                            - ((s_reg - 0x12) & 0xFF)
                    }
                };
            }
        }
        let scrolly = i32::from(self.scroll[2 * which + 1]);

        for y in 16..240i32 {
            let sx = scrollx[y as usize];
            let src_y = (y - scrolly).rem_euclid(256) as usize;
            let dst_row = (y as usize) * 256;
            for x in 0..256i32 {
                let src_x = (x - sx).rem_euclid(256) as usize;
                let pix = self.layer_buf[which][src_y * 256 + src_x];
                if pix != TRANSPARENT_PEN {
                    self.index_screen[dst_row + (x as usize)] = pix;
                }
            }
        }

        for &(_, min_x, min_y) in active_sprites {
            let x0 = min_x.max(0);
            let y0 = min_y.max(0);
            let x1 = (min_x + 16).min(256);
            let y1 = (min_y + 16).min(256);
            for y in y0..y1 {
                let sx = scrollx[y as usize];
                let src_y = (y - scrolly).rem_euclid(256) as usize;
                let dst_row = (y as usize) * 256;
                for x in x0..x1 {
                    let src_x = (x - sx).rem_euclid(256) as usize;
                    self.coll_layer_buf[which][dst_row + (x as usize)] =
                        self.layer_buf[which][src_y * 256 + src_x];
                }
            }
        }
    }

    fn draw_sprites(&mut self) {
        if (self.video_mode & 0x80) == 0 {
            return;
        }
        let flip_x_global = (self.video_mode & 0x01) != 0;
        let flip_y_global = (self.video_mode & 0x02) != 0;
        let min_x = if flip_x_global { 1 } else { 3 };
        let max_x = if flip_x_global { 252 } else { 254 };
        let page = self.sprite_page_offset();

        for sprite in (0..32usize).rev() {
            let which = sprite.wrapping_sub(1) & 31;
            if (0x10..=0x17).contains(&which) {
                continue;
            }
            let Some((raw_sx, raw_sy)) = self.get_sprite_xy(which) else {
                continue;
            };
            let offs = page + which * 4;
            let code = usize::from(self.sprite_ram[offs + 3] & 0x3F);
            let bank = usize::from((self.sprite_ram[offs + 3] & 0x40) != 0);
            let color = (2 * ((self.color_bank[1] >> 4) & 0x03)
                + ((self.sprite_ram[offs + 2] >> 2) & 0x01))
                << 3;
            let mut fx = (self.sprite_ram[offs + 2] & 0x01) != 0;
            let mut fy = (self.sprite_ram[offs + 2] & 0x02) != 0;
            let mut sx = i32::from(raw_sx);
            let mut sy = i32::from(raw_sy);
            if flip_x_global {
                sx = i32::from(238u8.wrapping_sub(raw_sx));
                fx = !fx;
            }
            if flip_y_global {
                sy = i32::from(242u8.wrapping_sub(raw_sy));
                fy = !fy;
            }

            // Draw primary and wrap-around (-256) copy.
            for base_x in [sx, sx - 256] {
                for py in 0..16i32 {
                    let dy = sy + py;
                    if !(16..240).contains(&dy) {
                        continue;
                    }
                    let src_y = if fy { 15 - py } else { py } as usize;
                    let dst_row = (dy as usize) * 256;
                    for px in 0..16i32 {
                        let dx = base_x + px;
                        if dx < min_x || dx > max_x {
                            continue;
                        }
                        let src_x = if fx { 15 - px } else { px } as usize;
                        let pen = self.read_sprite_pen(bank, code, src_x, src_y);
                        if pen != 0 {
                            self.index_screen[dst_row + (dx as usize)] = color | pen;
                        }
                    }
                }
            }
        }
    }

    fn check_collisions(&mut self, active_sprites: &[(usize, i32, i32)]) {
        if (self.video_mode & 0x80) == 0 {
            return;
        }
        let page = self.sprite_page_offset();

        // 1. Sprite-sprite collision detection (unflipped coordinates).
        let mut raw_sprites: Vec<(usize, u8, u8)> = Vec::with_capacity(24);
        for which in 0..32usize {
            if (0x10..=0x17).contains(&which) {
                continue;
            }
            if let Some((sx, sy)) = self.get_sprite_xy(which) {
                raw_sprites.push((which, sx, sy));
            }
        }

        for i in 0..raw_sprites.len() {
            let (w1, sx1, sy1) = raw_sprites[i];
            let o1 = page + w1 * 4;
            let code1 = usize::from(self.sprite_ram[o1 + 3] & 0x3F);
            let bank1 = usize::from((self.sprite_ram[o1 + 3] & 0x40) != 0);
            let fx1 = (self.sprite_ram[o1 + 2] & 0x01) != 0;
            let fy1 = (self.sprite_ram[o1 + 2] & 0x02) != 0;

            for &(w2, sx2, sy2) in &raw_sprites[i + 1..] {
                let dx_s = i32::from(sx1 as i8) - i32::from(sx2 as i8);
                let dy_s = i32::from(sy1 as i8) - i32::from(sy2 as i8);
                if dx_s.abs() >= 16 || dy_s.abs() >= 16 {
                    continue;
                }

                let o2 = page + w2 * 4;
                let code2 = usize::from(self.sprite_ram[o2 + 3] & 0x3F);
                let bank2 = usize::from((self.sprite_ram[o2 + 3] & 0x40) != 0);
                let fx2 = (self.sprite_ram[o2 + 2] & 0x01) != 0;
                let fy2 = (self.sprite_ram[o2 + 2] & 0x02) != 0;

                // Normalize coordinates to (0, 0) as in taitosj_v.cpp.
                let (nx1, nx2, minx) = if sx1 < sx2 {
                    let d = i32::from(sx2 - sx1);
                    (0, d, d)
                } else {
                    let d = i32::from(sx1 - sx2);
                    (d, 0, d)
                };
                let (ny1, ny2, miny) = if sy1 < sy2 {
                    let d = i32::from(sy2 - sy1);
                    (0, d, d)
                } else {
                    let d = i32::from(sy1 - sy2);
                    (d, 0, d)
                };

                let mut hit = false;
                'overlap: for y in miny..16 {
                    let py1 = y - ny1;
                    let py2 = y - ny2;
                    if !(0..16).contains(&py1) || !(0..16).contains(&py2) {
                        continue;
                    }
                    let sy_a = if fy1 { 15 - py1 } else { py1 } as usize;
                    let sy_b = if fy2 { 15 - py2 } else { py2 } as usize;
                    for x in minx..16 {
                        let px1 = x - nx1;
                        let px2 = x - nx2;
                        if !(0..16).contains(&px1) || !(0..16).contains(&px2) {
                            continue;
                        }
                        let sx_a = if fx1 { 15 - px1 } else { px1 } as usize;
                        let sx_b = if fx2 { 15 - px2 } else { px2 } as usize;
                        if self.read_sprite_pen(bank1, code1, sx_a, sy_a) != 0
                            && self.read_sprite_pen(bank2, code2, sx_b, sy_b) != 0
                        {
                            hit = true;
                            break 'overlap;
                        }
                    }
                }

                if hit {
                    let target = if w2 == 0x1F { w1 } else { w2 };
                    let mut reg = target >> 3;
                    if reg == 3 {
                        reg = 2;
                    }
                    self.collision_reg[reg] |= 1 << (target & 7);
                }
            }
        }

        // 2. Sprite-layer collision detection.
        let flip_x_global = (self.video_mode & 0x01) != 0;
        let flip_y_global = (self.video_mode & 0x02) != 0;
        let check_l0 = (self.video_mode & 0x10) != 0;
        let check_l1 = (self.video_mode & 0x20) != 0;
        let check_l2 = (self.video_mode & 0x40) != 0;

        for &(which, min_x, min_y) in active_sprites {
            let offs = page + which * 4;
            let code = usize::from(self.sprite_ram[offs + 3] & 0x3F);
            let bank = usize::from((self.sprite_ram[offs + 3] & 0x40) != 0);
            let fx = ((self.sprite_ram[offs + 2] & 0x01) != 0) ^ flip_x_global;
            let fy = ((self.sprite_ram[offs + 2] & 0x02) != 0) ^ flip_y_global;

            let x0 = min_x.max(0);
            let y0 = min_y.max(0);
            let x1 = (min_x + 16).min(256);
            let y1 = (min_y + 16).min(256);
            let mut res = 0u8;

            for y in y0..y1 {
                let py = y - min_y;
                let src_y = if fy { 15 - py } else { py } as usize;
                let row = (y as usize) * 256;
                for x in x0..x1 {
                    let px = x - min_x;
                    let src_x = if fx { 15 - px } else { px } as usize;
                    if self.read_sprite_pen(bank, code, src_x, src_y) != 0 {
                        let idx = row + (x as usize);
                        if check_l0 && self.coll_layer_buf[0][idx] != TRANSPARENT_PEN {
                            res |= 0x01;
                        }
                        if check_l1 && self.coll_layer_buf[1][idx] != TRANSPARENT_PEN {
                            res |= 0x02;
                        }
                        if check_l2 && self.coll_layer_buf[2][idx] != TRANSPARENT_PEN {
                            res |= 0x04;
                        }
                    }
                }
            }
            self.collision_reg[3] |= res;
        }
    }

    fn render_frame(&mut self, update_rgba: bool) {
        self.update_palette();
        self.render_layers();

        let flip_x = (self.video_mode & 0x01) != 0;
        let flip_y = (self.video_mode & 0x02) != 0;
        let mut active_sprites: Vec<(usize, i32, i32)> = Vec::with_capacity(24);
        for which in 0..32usize {
            if (0x10..=0x17).contains(&which) {
                continue;
            }
            if let Some((raw_sx, raw_sy)) = self.get_sprite_xy(which) {
                let sx =
                    if flip_x { i32::from(238u8.wrapping_sub(raw_sx)) } else { i32::from(raw_sx) };
                let sy =
                    if flip_y { i32::from(242u8.wrapping_sub(raw_sy)) } else { i32::from(raw_sy) };
                active_sprites.push((which, sx, sy));
            }
        }

        // Fill background with color_bank[1] bits 0..2 * 8.
        let bg_pen = (self.color_bank[1] & 0x07) << 3;
        self.index_screen[16 * 256..240 * 256].fill(bg_pen);

        let order = self.draw_order[usize::from(self.video_priority & 0x1F)];
        for layer_id in order {
            if layer_id == 0 {
                self.draw_sprites();
            } else {
                let layer = usize::from(layer_id - 1);
                if self.profile.is_kikstart {
                    self.copy_layer_kikstart(layer, &active_sprites);
                } else {
                    self.copy_layer_standard(layer, &active_sprites);
                }
            }
        }

        // Always update hardware collision detection registers every frame (required by game logic).
        self.check_collisions(&active_sprites);

        if update_rgba {
            let rgba = self.framebuffer.rgba_mut();
            for vis_y in 0..SCREEN_HEIGHT {
                let src_row = (vis_y + 16) * 256;
                let dst_row = vis_y * SCREEN_WIDTH * 4;
                for x in 0..SCREEN_WIDTH {
                    let pen = usize::from(self.index_screen[src_row + x] & 0x3F);
                    let c = self.palette.get(pen);
                    let dst = dst_row + x * 4;
                    rgba[dst..dst + 4].copy_from_slice(&c);
                }
            }
        }
    }

    fn advance_audio_line(&mut self, main_cycles: u64, render_audio: bool) {
        let sample_rate = u64::from(DEFAULT_SAMPLE_RATE);
        self.audio_sample_accum += main_cycles * sample_rate;
        let samples = (self.audio_sample_accum / MAIN_CLOCK_HZ) as usize;
        self.audio_sample_accum %= MAIN_CLOCK_HZ;

        let ay_num = main_cycles * AY_CLOCKS_PER_LINE + self.ay_clock_accum;
        let total_ay = ay_num / MAIN_CYCLES_PER_LINE;
        self.ay_clock_accum = ay_num % MAIN_CYCLES_PER_LINE;

        if !render_audio || samples == 0 {
            if total_ay > 0 {
                for chip in &mut self.ay {
                    chip.clock_many(total_ay as u32);
                }
            }
            return;
        }

        let per_sample = total_ay / (samples as u64);
        let mut rem = total_ay % (samples as u64);
        for _ in 0..samples {
            let step = per_sample + u64::from(rem > 0);
            rem = rem.saturating_sub(1);
            if step > 0 {
                for chip in &mut self.ay {
                    chip.clock_many(step as u32);
                }
            }
            let sample = if self.sound_enable {
                // The first chip has mixing resistors, the others have their outputs tied.
                let ay_mix = self.ay[0].output() * 0.15 * 0.73
                    + self.ay[1].output_tied() * 0.50
                    + self.ay[2].output_tied() * 0.50
                    + self.ay[3].output_tied();
                // 8-bit R-2R DAC scaled by inverted 8-bit volume ladder.
                let dac_centered = (f32::from(self.dac_data) - 128.0) / 128.0;
                let vol_scale = f32::from(self.dac_vol) / 255.0;
                let dac_out = dac_centered * vol_scale * 0.15 * 32_768.0;
                half((ay_mix * SSG as f32 + dac_out) as i32)
            } else {
                0
            };
            self.mono_scratch.push(sample);
        }
    }
}

struct SjMainBus<'a> {
    board: &'a mut TaitoSjBoard,
}

impl Z80Bus for SjMainBus<'_> {
    fn read(&mut self, address: u16, at: u64) -> u8 {
        self.board.main_read(address, at, false)
    }

    fn write(&mut self, address: u16, value: u8, at: u64) {
        self.board.main_write(address, value, at, false);
    }

    fn input(&mut self, _port: u16, _at: u64) -> u8 {
        0xFF
    }

    fn output(&mut self, _port: u16, _value: u8, _at: u64) -> u32 {
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        self.board.main_irq_pending
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.board.main_irq_pending { at } else { u64::MAX }
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        self.board.main_irq_pending = false;
        0xFF
    }
}

struct SjAudioBus<'a> {
    board: &'a mut TaitoSjBoard,
}

impl Z80Bus for SjAudioBus<'_> {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        self.board.audio_read(address)
    }

    fn write(&mut self, address: u16, value: u8, _at: u64) {
        self.board.audio_write(address, value);
    }

    fn input(&mut self, _port: u16, _at: u64) -> u8 {
        0xFF
    }

    fn output(&mut self, _port: u16, _value: u8, _at: u64) -> u32 {
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        self.board.audio_irq_pending
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.board.audio_irq_pending { at } else { u64::MAX }
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        self.board.audio_irq_pending = false;
        0xFF
    }

    fn nmi(&mut self, _at: u64) -> bool {
        if self.board.sound_nmi_pending {
            self.board.sound_nmi_pending = false;
            true
        } else {
            false
        }
    }

    fn next_nmi(&mut self, at: u64) -> u64 {
        if self.board.sound_nmi_pending { at } else { u64::MAX }
    }
}

struct SjMcuBus<'a> {
    board: &'a mut TaitoSjBoard,
}

impl M6805Bus for SjMcuBus<'_> {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        self.board.mcu.rom[usize::from(address & 0x07FF)]
    }

    fn read_port(&mut self, port: u8, _at: u64) -> u8 {
        match port {
            m6805_port::A => self.board.mcu.get_bus_val(),
            m6805_port::C => {
                (if self.board.mcu.zready { 0x01 } else { 0x00 })
                    | (if self.board.mcu.zaccept { 0x02 } else { 0x00 })
                    | (if self.board.mcu.busak { 0x00 } else { 0x04 })
            }
            _ => 0xFF,
        }
    }

    fn write_port(&mut self, port: u8, value: u8, _ddr: u8, _at: u64) {
        match port {
            m6805_port::A => {
                self.board.mcu.pa_val = value;
                if (self.board.mcu.pb_val & 0x40) == 0 {
                    let bus_val = self.board.mcu.get_bus_val();
                    self.board.mcu.addr = (self.board.mcu.addr & 0xFF00) | u16::from(bus_val);
                }
            }
            m6805_port::B => {
                let prev = self.board.mcu.pb_val;
                let diff = prev ^ value;
                let bus_val = self.board.mcu.get_bus_val();
                let mut inc_addr = false;

                // PB1 (68LRD): rising edge clears Z80-to-MCU ready flag and MCU /INT.
                if (diff & value & 0x02) != 0 {
                    self.board.mcu.zready = false;
                }

                // PB2 (68LWR): rising edge latches bus_val into mcu_data and clears zaccept.
                if (diff & value & 0x04) != 0 {
                    self.board.mcu.mcu_data = bus_val;
                    self.board.mcu.zaccept = false;
                }

                // PB3 (BUSRQ): active low requests Z80 bus (granted immediately on busak).
                if (diff & 0x08) != 0 {
                    let req = (value & 0x08) == 0;
                    self.board.mcu.busrq = req;
                    self.board.mcu.busak = req;
                }

                // PB4 (68WRITE): active low writes bus_val to main Z80 memory at mcu.addr.
                if (diff & 0x10) != 0 {
                    if (value & 0x10) == 0 {
                        let a = self.board.mcu.addr;
                        let cyc = self.board.main_cpu.cycles();
                        self.board.main_write(a, bus_val, cyc, true);
                    } else if (value & 0x20) != 0 {
                        inc_addr = true;
                    }
                }

                // PB5 (68READ): active low reads main Z80 memory at mcu.addr into read_data.
                if (diff & 0x20) != 0 {
                    if (value & 0x20) == 0 {
                        let a = self.board.mcu.addr;
                        let cyc = self.board.main_cpu.cycles();
                        self.board.mcu.read_data = self.board.main_read(a, cyc, true);
                    } else if (value & 0x10) != 0 {
                        inc_addr = true;
                    }
                }

                // PB6 (LAL): low loads low byte of mcu.addr; otherwise optional post-increment.
                if (value & 0x40) == 0 {
                    self.board.mcu.addr = (self.board.mcu.addr & 0xFF00) | u16::from(bus_val);
                } else if inc_addr {
                    let lo = self.board.mcu.addr.wrapping_add(1) & 0x00FF;
                    self.board.mcu.addr = (self.board.mcu.addr & 0xFF00) | lo;
                }

                // PB7 (UAL): low loads high byte of mcu.addr.
                if (value & 0x80) == 0 {
                    self.board.mcu.addr =
                        (self.board.mcu.addr & 0x00FF) | (u16::from(bus_val) << 8);
                }

                self.board.mcu.pb_val = value;
            }
            _ => {}
        }
    }

    fn irq(&mut self, _at: u64) -> bool {
        self.board.mcu.zready
    }
}

impl ArcadeDriver for TaitoSjBoard {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.rom_set
    }

    fn hardware_summary(&self) -> String {
        let mcu_str = if self.mcu.enabled { " + MC68705P5 MCU" } else { "" };
        format!("Taito SJ System: 2x Z80 (4/3 MHz){mcu_str} + 4x AY-3-8910 + DAC (256x224)")
    }

    fn reset(&mut self) {
        self.main_ram.fill(0);
        self.extra_ram.fill(0);
        self.char_ram.fill(0);
        for v in &mut self.video_ram {
            v.fill(0);
        }
        self.col_scroll_ram.fill(0);
        self.sprite_ram.fill(0);
        self.palette_ram.fill(0);
        self.kikstart_scroll_ram.fill(0);
        self.audio_ram.fill(0);
        self.scroll = [0; 6];
        self.color_bank = [0; 2];
        self.video_mode = 0;
        self.video_priority = 0;
        self.collision_reg = [0; 4];
        self.gfx_pointer = 0;
        self.main_rom_bank = 0;
        self.sound_enable = false;
        self.sound_latch_data = 0;
        self.sound_latch_flag = false;
        self.sound_semaphore2 = false;
        self.sound_nmi_enable = false;
        self.sound_nmi_prev = false;
        self.sound_nmi_pending = false;
        self.input_port_4_f0 = 0;
        self.dac_data = 0x80;
        self.dac_vol = 0;
        self.spacecr_prot_value = 0;
        self.protection_value = 0;
        self.kikstart_gears = [0x01, 0x01];
        self.main_irq_pending = false;
        self.audio_irq_pending = false;
        self.audio_irq_accum = 0;
        self.ay_clock_accum = 0;
        self.audio_sample_accum = 0;
        self.ay = std::array::from_fn(|_| Ym2149::ay38910());
        self.ay_addr = [0; 4];
        self.main_cpu = crate::z80::power_on();
        self.audio_cpu = crate::z80::power_on();
        self.reset_mcu();
        self.framebuffer.clear([0, 0, 0, 0xFF]);
        self.audio_mixer.reset();
        self.frame_count = 0;
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.input = *input;
        self.mono_scratch.clear();

        let speed_pct = u64::from(self.config.cpu_speed_percent.clamp(50, 400));
        let line_main = (MAIN_CYCLES_PER_LINE * speed_pct) / 100;
        let line_audio = AUDIO_CYCLES_PER_LINE;
        let line_mcu = MCU_CYCLES_PER_LINE;

        for line in 0..VTOTAL {
            if line == 240 {
                self.main_irq_pending = true;
            }

            let main_line_start = self.main_cpu.cycles();
            let audio_line_start = self.audio_cpu.cycles();
            let mcu_line_start = self.mcu.cpu.cycles();

            for slice in 0..SLICES_PER_LINE {
                let frac = slice + 1;
                let main_target = main_line_start + (line_main * frac) / SLICES_PER_LINE;
                let audio_target = audio_line_start + (line_audio * frac) / SLICES_PER_LINE;
                let mcu_target = mcu_line_start + (line_mcu * frac) / SLICES_PER_LINE;

                // 1. Step Main Z80 (halted while MCU holds BUSRQ).
                if !self.mcu.busrq {
                    let mut cpu = std::mem::replace(&mut self.main_cpu, crate::z80::power_on());
                    {
                        let mut bus = SjMainBus { board: self };
                        cpu.run(&mut bus, main_target);
                    }
                    self.main_cpu = cpu;
                }

                // 2. Step Security MCU.
                if self.mcu.enabled && self.mcu.cpu.cycles() < mcu_target {
                    let mut mcu_cpu =
                        std::mem::replace(&mut self.mcu.cpu, M6805Cpu::new(M6805Model::Mc68705P3));
                    {
                        let mut bus = SjMcuBus { board: self };
                        mcu_cpu.run(&mut bus, mcu_target);
                    }
                    self.mcu.cpu = mcu_cpu;
                }

                // 3. Step Audio Z80 and check 36.621 Hz periodic IRQ.
                let mut acpu = std::mem::replace(&mut self.audio_cpu, crate::z80::power_on());
                let a_start = acpu.cycles();
                {
                    let mut bus = SjAudioBus { board: self };
                    acpu.run(&mut bus, audio_target);
                }
                let a_ran = acpu.cycles().saturating_sub(a_start);
                self.audio_cpu = acpu;

                self.audio_irq_accum += a_ran;
                if self.audio_irq_accum >= AUDIO_IRQ_PERIOD {
                    self.audio_irq_accum -= AUDIO_IRQ_PERIOD;
                    self.audio_irq_pending = true;
                }
            }

            self.advance_audio_line(MAIN_CYCLES_PER_LINE, render_audio);
        }

        // Always execute render pass so collision registers stay accurate even when skipping video.
        self.render_frame(render_video);

        if render_audio {
            let n = self.mono_scratch.len();
            self.audio_mixer.begin_frame(n);
            self.audio_mixer.mix_mono(&self.mono_scratch, DOUBLE);
            let _ = self.audio_mixer.finish_frame(false);
        }
        self.frame_count += 1;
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
    }

    fn fast_boot_frames(&self) -> usize {
        90
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.main_ram)
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"TTSJ", 2, |io, ver| {
            self.main_cpu.state(io);
            self.audio_cpu.state(io);
            self.mcu.state(io);
            for chip in &mut self.ay {
                chip.state(io);
            }
            self.ay_addr.state(io);
            self.main_ram.state(io);
            self.extra_ram.state(io);
            self.char_ram.state(io);
            for v in &mut self.video_ram {
                v.state(io);
            }
            self.col_scroll_ram.state(io);
            self.sprite_ram.state(io);
            self.palette_ram.state(io);
            self.kikstart_scroll_ram.state(io);
            self.audio_ram.state(io);
            self.scroll.state(io);
            self.color_bank.state(io);
            self.video_mode.state(io);
            self.video_priority.state(io);
            self.collision_reg.state(io);
            self.gfx_pointer.state(io);
            self.main_rom_bank.state(io);
            self.sound_enable.state(io);
            self.sound_latch_data.state(io);
            self.sound_latch_flag.state(io);
            self.sound_semaphore2.state(io);
            self.sound_nmi_enable.state(io);
            self.sound_nmi_prev.state(io);
            if ver >= 2 {
                self.sound_nmi_pending.state(io);
            } else if io.loading() {
                self.sound_nmi_pending = false;
            }
            self.input_port_4_f0.state(io);
            self.dac_data.state(io);
            self.dac_vol.state(io);
            self.spacecr_prot_value.state(io);
            self.protection_value.state(io);
            self.kikstart_gears.state(io);
            self.main_irq_pending.state(io);
            self.audio_irq_pending.state(io);
            self.audio_irq_accum.state(io);
            self.ay_clock_accum.state(io);
            self.audio_sample_accum.state(io);
            self.audio_mixer.state(io);
            self.frame_count.state(io);
        });
        if io.loading() {
            // Re-render framebuffer without mutating collision registers.
            let saved_coll = self.collision_reg;
            self.render_frame(true);
            self.collision_reg = saved_coll;
        }
    }
}

/// Converts the 256-byte Taito SJ priority PROM into 32 4-layer draw orders (back to front).
fn compute_draw_order(prom: &[u8]) -> [[u8; 4]; 32] {
    let mut order = [[3, 2, 1, 0]; 32];
    if prom.len() < 256 {
        return order;
    }
    for (i, row) in order.iter_mut().enumerate() {
        let mut mask = 0usize;
        for j in (0..4).rev() {
            let raw = prom[0x10 * (i & 0x0F) + mask] & 0x0F;
            let data = if (i & 0x10) != 0 { raw >> 2 } else { raw & 0x03 };
            mask |= 1usize << data;
            row[j] = data;
        }
    }
    order
}

/// Constructs a Taito SJ System board driver instance.
///
/// # Errors
/// Returns an error if required ROM regions are missing or invalid.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(TaitoSjBoard::new(rom_set, config)?))
}

#[cfg(test)]
mod tests {
    use cab_rom::{
        EmptyRomSource, LoadedRomSet, Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc,
        ScreenSpec, build_stored_zip, load_rom_set,
    };
    use forge_state::StateIo;

    use super::*;
    use crate::taito::classic_mod::taitosj_roms::{ELEVATOR_DESC, JUNGLEK_DESC, ROM_SETS};

    static SYNTH_REGIONS: &[RomRegionDesc] = &[
        RomRegionDesc {
            name: "maincpu",
            total_size: 0x12000,
            fill_byte: 0x00,
            entries: &[RomEntry {
                name: "main.bin",
                size: 0x12000,
                crc32: 0,
                offset: 0,
                flags: RomFlags::NONE,
            }],
        },
        RomRegionDesc {
            name: "audiocpu",
            total_size: 0x10000,
            fill_byte: 0x00,
            entries: &[RomEntry {
                name: "audio.bin",
                size: 0x10000,
                crc32: 0,
                offset: 0,
                flags: RomFlags::NONE,
            }],
        },
        RomRegionDesc {
            name: "gfx",
            total_size: 0x8000,
            fill_byte: 0x00,
            entries: &[RomEntry {
                name: "gfx.bin",
                size: 0x8000,
                crc32: 0,
                offset: 0,
                flags: RomFlags::NONE,
            }],
        },
        RomRegionDesc {
            name: "proms",
            total_size: 0x100,
            fill_byte: 0x00,
            entries: &[RomEntry {
                name: "prom.bin",
                size: 0x100,
                crc32: 0,
                offset: 0,
                flags: RomFlags::NONE,
            }],
        },
    ];

    static SYNTH_DESC: RomSetDesc = RomSetDesc {
        shortname: "junglek",
        parent: None,
        bios: None,
        description: "Synthetic Taito SJ",
        year: "1982",
        manufacturer: "Taito",
        driver_id: DRIVER_ID,
        screen: ScreenSpec {
            width: 256,
            height: 224,
            refresh_hz: 59.1856,
            orientation: Orientation::Horizontal,
        },
        players: 2,
        buttons: 2,
        uses_pointer: false,
        uses_analog: false,
        regions: SYNTH_REGIONS,
    };

    fn synthetic_sj_set() -> LoadedRomSet {
        let mut maincpu = vec![0x00u8; 0x12000];
        // Unmute sound ($D50E = $02), set palette entry 0 to bright blue ($D200=$FF, $D201=$F8),
        // enable layer 0 ($D600 = $10), trigger AY0 tone, loop forever.
        let main_prog: &[u8] = &[
            0x3E, 0x02, 0x32, 0x0E, 0xD5, // bankswitch_w: sound enable
            0x3E, 0xFF, 0x32, 0x00, 0xD2, // palette 0 hi (R bit2=0)
            0x3E, 0xF8, 0x32, 0x01, 0xD2, // palette 0 lo (B=7 -> 255)
            0x3E, 0x10, 0x32, 0x00, 0xD6, // video_mode = layer 0 on
            0x3E, 0x07, 0x32, 0x0E, 0xD4, // AY0 mixer
            0x3E, 0x3E, 0x32, 0x0F, 0xD4, // enable tone A
            0x3E, 0x00, 0x32, 0x0E, 0xD4, // AY0 period lo
            0x3E, 0x60, 0x32, 0x0F, 0xD4, // period 0x60
            0x3E, 0x08, 0x32, 0x0E, 0xD4, // AY0 vol A
            0x3E, 0x0F, 0x32, 0x0F, 0xD4, // max vol
            0x18, 0xFE, // JR $
        ];
        maincpu[..main_prog.len()].copy_from_slice(main_prog);

        let mut audiocpu = vec![0x00u8; 0x10000];
        audiocpu[0] = 0x18;
        audiocpu[1] = 0xFE;

        let gfx = vec![0x00u8; 0x8000];
        let proms = vec![0x00u8; 0x100];

        let zip = build_stored_zip(&[
            ("main.bin", &maincpu),
            ("audio.bin", &audiocpu),
            ("gfx.bin", &gfx),
            ("prom.bin", &proms),
        ]);
        load_rom_set(&SYNTH_DESC, &zip, &EmptyRomSource).expect("load synthetic sj")
    }

    #[test]
    fn catalog_and_synthetic_step_and_savestate_determinism() {
        assert_eq!(ROM_SETS.len(), 27);
        assert_eq!(ELEVATOR_DESC.driver_id, DRIVER_ID);
        assert_eq!(JUNGLEK_DESC.driver_id, DRIVER_ID);

        let rom_set = synthetic_sj_set();
        let mut drv = create_driver(&rom_set, &DriverConfig::default()).expect("driver");
        let input = FrameInput::default();
        drv.step_frame(&input, true, true);

        let vf = drv.video_frame();
        assert_eq!((vf.width, vf.height), (256, 224));
        // Background fill uses palette entry 0 -> bright blue (0, 0, 255, 255).
        assert_eq!(&vf.rgba[0..4], &[0, 0, 255, 255]);
        assert!(!drv.audio_samples().is_empty());

        let mut saver = StateIo::save();
        drv.state(&mut saver);
        assert!(saver.failed().is_none());
        let blob = saver.into_bytes();

        for _ in 0..3 {
            drv.step_frame(&input, true, true);
        }
        let expected_video = drv.video_frame().rgba.to_vec();
        let expected_audio = drv.audio_samples().to_vec();

        let mut loader = StateIo::load(blob);
        drv.state(&mut loader);
        assert!(loader.failed().is_none());
        for _ in 0..3 {
            drv.step_frame(&input, true, true);
        }
        assert_eq!(drv.video_frame().rgba, expected_video.as_slice());
        assert_eq!(drv.audio_samples(), expected_audio.as_slice());
    }
}
