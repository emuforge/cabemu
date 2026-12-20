//! Toaplan 2 / Raizing GP9001 arcade board drivers (`raizing`, `batrider`,
//! `snowbro2`, `truxton2`, `enmadaio`).
//!
//! Hardware architecture, memory maps, GP9001 VDP, Toaplan text tilemap,
//! Raizing GAL OKI6295 banking, Batrider/Battle Bakraid DMA and sound-latch
//! handshaking, and ROM set manifests are derived from audited MAME `mame0289`
//! (`src/mame/toaplan/gp9001.h`, `gp9001.cpp`, `toaplan_txtilemap.h`,
//! `toaplan_txtilemap.cpp`, `toaplan_coincounter.cpp`, `toaplipt.h`,
//! `raizing.h`, `raizing.cpp`, `raizing_batrider.cpp`, `snowbro2.cpp`,
//! `truxton2.cpp`, `enmadaio.cpp`, BSD-3-Clause).

pub mod gp9001;
pub mod manifests;
pub mod txtilemap;

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::levels::{MSM6295, YM2151, route};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_eeprom::microwire::Eeprom93c66;
use forge_m68000::{Bus as M68kBus, Cpu as M68kCpu};
use forge_oki6295::Oki6295;
use forge_state::{StateIo, Stateful};
use forge_ym2151::Ym2151;
use forge_ymz280b::Ymz280b;
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use crate::registry::DriverFactory;
use crate::shmup16::toaplan::raizing::gp9001::{
    Gp9001, Gp9001Gfx, SCREEN_HEIGHT, SCREEN_WIDTH, TOTAL_HTOTAL, TOTAL_VTOTAL, VBLANK_LINE,
    VINT_LINE,
};
use crate::shmup16::toaplan::raizing::manifests::{
    BoardKind, DRIVER_BATRIDER, DRIVER_ENMADAIO, DRIVER_RAIZING, DRIVER_SNOWBRO2, DRIVER_TRUXTON2,
    GameProfile, ROM_SETS, profile_for,
};
use crate::shmup16::toaplan::raizing::txtilemap::{ToaplanTxTilemap, TxGfxMode};
use crate::shmup16::toaplan::{pal5bit, state_u16_slice};
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, Region, VideoFrame};

/// Video master crystal frequency (27 MHz; pixel clock is `27 MHz / 4 = 6.75 MHz`).
const MASTER_CLOCK_HZ: u64 = 27_000_000;
/// Master clock cycles per scanline (`432 * 4 = 1728`).
const MASTER_CYCLES_PER_LINE: u64 = (TOTAL_HTOTAL as u64) * 4;
/// Master clock cycles per frame (`262 * 1728 = 452,736` -> `59.6374 Hz`).
const MASTER_CYCLES_PER_FRAME: u64 = (TOTAL_VTOTAL as u64) * MASTER_CYCLES_PER_LINE;
/// Battle Bakraid Z80 periodic timer IRQ interval (`32 MHz / 6 / 12000 = 444.44 Hz`).
const BBAKRAID_Z80_IRQ_PERIOD: u64 = 12_000;

static RAIZING_DRIVERS: &[DriverFactory] = &[
    DriverFactory {
        driver_id: DRIVER_RAIZING,
        family_name: "Raizing / Eighting GP9001 (Sorcer Striker / Kingdom Grandprix / Battle Garegga)",
        create: create_driver,
    },
    DriverFactory {
        driver_id: DRIVER_BATRIDER,
        family_name: "Raizing / Eighting GP9001 (Armed Police Batrider / Battle Bakraid)",
        create: create_driver,
    },
    DriverFactory {
        driver_id: DRIVER_SNOWBRO2,
        family_name: "Toaplan 2 / Hanafram GP9001 (Snow Bros. 2)",
        create: create_driver,
    },
    DriverFactory {
        driver_id: DRIVER_TRUXTON2,
        family_name: "Toaplan 2 GP9001 (Truxton II / Tatsujin Oh)",
        create: create_driver,
    },
    DriverFactory {
        driver_id: DRIVER_ENMADAIO,
        family_name: "Toaplan 2 GP9001 (Enma Daio)",
        create: create_driver,
    },
];

/// Returns all registered Toaplan 2 / Raizing driver factories.
#[must_use]
pub fn drivers() -> &'static [DriverFactory] {
    RAIZING_DRIVERS
}

/// Returns all static ROM set descriptors for Toaplan 2 / Raizing boards.
#[must_use]
pub fn rom_sets() -> Vec<&'static RomSetDesc> {
    ROM_SETS.to_vec()
}

/// Registry constructor for [`RaizingBoard`].
///
/// # Errors
/// Returns an error if required ROM regions are missing.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(RaizingBoard::new(rom_set, config)?))
}

/// 256 KiB banked view window for Raizing's GAL-driven OKI6295 banking (NMK112-like).
#[derive(Clone, Debug)]
struct RaizingOkiBanker {
    slots: [u8; 4],
    window: Vec<u8>,
}

impl RaizingOkiBanker {
    fn new(rom: &[u8]) -> Self {
        let mut banker = Self { slots: [0; 4], window: vec![0; 0x40000] };
        banker.rebuild_all(rom);
        banker
    }

    fn reset(&mut self, rom: &[u8]) {
        self.slots = [0; 4];
        self.rebuild_all(rom);
    }

    fn set_slot(&mut self, slot: usize, bank: u8, rom: &[u8]) {
        let slot = slot & 3;
        let bank = bank & 0x0F;
        if self.slots[slot] == bank {
            return;
        }
        self.slots[slot] = bank;
        self.apply_slot(slot, bank, rom);
    }

    fn rebuild_all(&mut self, rom: &[u8]) {
        for slot in 0..4 {
            let bank = self.slots[slot];
            self.apply_slot(slot, bank, rom);
        }
    }

    fn apply_slot(&mut self, slot: usize, bank: u8, rom: &[u8]) {
        if rom.is_empty() {
            self.window.fill(0);
            return;
        }
        let num_banks = (rom.len() / 0x10000).max(1);
        let bank_off = (usize::from(bank) % num_banks) * 0x10000;

        // Phrase table sub-bank (256 bytes at slot * 0x100).
        let pt_off = slot * 0x100;
        if bank_off + pt_off + 0x100 <= rom.len() {
            self.window[pt_off..pt_off + 0x100]
                .copy_from_slice(&rom[bank_off + pt_off..bank_off + pt_off + 0x100]);
        }

        // Sample payload sub-bank (slot 0: 0x0400..0xFFFF; slots 1..3: full 64 KiB).
        if slot == 0 {
            if bank_off + 0x10000 <= rom.len() {
                self.window[0x0400..0x10000]
                    .copy_from_slice(&rom[bank_off + 0x0400..bank_off + 0x10000]);
            }
        } else {
            let dst_off = slot * 0x10000;
            if bank_off + 0x10000 <= rom.len() {
                self.window[dst_off..dst_off + 0x10000]
                    .copy_from_slice(&rom[bank_off..bank_off + 0x10000]);
            }
        }
    }

    #[inline]
    fn as_slice(&self) -> &[u8] {
        &self.window
    }
}

/// Mutable board state shared by the 68000 and Z80 bus adapters.
struct RaizingState {
    profile: GameProfile,

    // Immutable loaded ROMs.
    main_rom: Vec<u8>,
    audio_rom: Vec<u8>,
    gp9001_gfx: Gp9001Gfx,
    text_rom: Vec<u8>,
    oki1_rom: Vec<u8>,
    oki2_rom: Vec<u8>,
    ymz_rom: Vec<u8>,

    // Main RAM (64 KiB) & scratch RAMs.
    main_ram: Vec<u8>,
    shared_ram: Vec<u8>, // 8 KiB shared 68K/Z80 RAM (raizing.cpp) or Z80 RAM (batrider/bbakraid: 8/16 KiB)
    unused_pal_ram: Vec<u16>, // 0x401000..0x4017FF (sstriker/kingdmgp)
    tx_extra_ram: Vec<u16>, // 0x503200..0x503FFF (raizing) or 0x403200..0x403FFF (truxton2)

    // Video hardware.
    vdp: Gp9001,
    tx: Option<ToaplanTxTilemap>,
    palette_ram: Vec<u16>, // 2048 entries xBGR_555
    pen_buf: Vec<u16>,
    pri_buf: Vec<u8>,

    // Audio CPU / latch / banking state.
    z80_bank: u8,
    z80_busreq: bool,
    z80_cycle_bias: u64,
    z80_reset_pending: bool,
    z80_nmi_line: bool,
    z80_nmi_edge: bool,
    soundlatch: [u8; 4],
    soundlatch0_pending: bool,
    snd_irq_to_68k: bool,
    bbakraid_next_z80_irq: u64,
    bbakraid_z80_irq_pending: bool,

    // Sound chips & OKI banking.
    ym2151: Ym2151,
    oki1: Oki6295,
    oki2: Oki6295,
    ymz280b: Ymz280b,
    oki1_gal: Option<RaizingOkiBanker>,
    oki2_gal: Option<RaizingOkiBanker>,
    oki1_simple_bank: u8,

    // Persistent 93C66 EEPROM (Battle Bakraid).
    eeprom: Eeprom93c66,

    // Timing & lazy audio catch-up cursors (all anchored on 27 MHz master clock).
    master_cycle: u64,
    line_start_master: u64,
    current_scanline: u32,
    ym_master_cycle: u64,
    ym_sample_rem: u64,
    oki1_master_cycle: u64,
    oki1_sample_rem: u64,
    oki2_master_cycle: u64,
    oki2_sample_rem: u64,
    ymz_master_cycle: u64,
    ymz_sample_rem: u64,
    render_audio_now: bool,
    ym_buf: Vec<i16>,
    oki1_buf: Vec<i16>,
    oki2_buf: Vec<i16>,
    ymz_buf: Vec<i16>,

    // Input & configuration snapshot.
    input: FrameInput,
    driver_cfg: DriverConfig,
    enmadaio_dial: u8,
}

impl RaizingState {
    fn kind(&self) -> BoardKind {
        self.profile.kind
    }

    fn has_z80(&self) -> bool {
        !self.audio_rom.is_empty()
            && matches!(
                self.kind(),
                BoardKind::Sstriker
                    | BoardKind::Kingdmgp
                    | BoardKind::Bgaregga
                    | BoardKind::BgareggaBootleg
                    | BoardKind::Batrider
                    | BoardKind::Bbakraid
            )
    }

    fn has_ym2151(&self) -> bool {
        self.kind() != BoardKind::Bbakraid
    }

    fn has_oki1(&self) -> bool {
        self.kind() != BoardKind::Bbakraid
    }

    fn has_oki2(&self) -> bool {
        self.kind() == BoardKind::Batrider
    }

    fn has_ymz280b(&self) -> bool {
        self.kind() == BoardKind::Bbakraid
    }

    fn m68k_clock_hz(&self) -> u64 {
        let base = if self.kind() == BoardKind::Enmadaio { 10_000_000 } else { 16_000_000 };
        let pct = u64::from(self.driver_cfg.cpu_speed_percent.clamp(25, 400));
        (base * pct) / 100
    }

    fn vint_ipl(&self) -> u8 {
        match self.kind() {
            BoardKind::Bbakraid => 1,
            BoardKind::Batrider | BoardKind::Truxton2 => 2,
            _ => 4,
        }
    }

    fn snd_irq_ipl(&self) -> u8 {
        match self.kind() {
            BoardKind::Batrider => 4,
            BoardKind::Bbakraid => 2,
            _ => 0,
        }
    }

    fn current_m68k_ipl(&self) -> u8 {
        let mut level = 0u8;
        if self.vdp.vint_irq {
            level = level.max(self.vint_ipl());
        }
        if self.snd_irq_to_68k {
            level = level.max(self.snd_irq_ipl());
        }
        level
    }

    /// Returns `(numerator, denominator)` of the YM2151 native sample rate in Hz.
    fn ym_rate(&self) -> (u64, u64) {
        match self.kind() {
            BoardKind::Bgaregga | BoardKind::BgareggaBootleg | BoardKind::Batrider => (62_500, 1),
            _ => (27_000_000, 512), // 27 MHz / 8 / 64 = 52,734.375 Hz
        }
    }

    /// Returns `(numerator, denominator)` of OKI1 native sample rate in Hz.
    fn oki1_rate(&self) -> (u64, u64) {
        match self.kind() {
            BoardKind::Sstriker | BoardKind::Kingdmgp => (1_000_000, 132),
            BoardKind::Bgaregga | BoardKind::BgareggaBootleg => (2_000_000, 132),
            BoardKind::Batrider => (3_200_000, 132),
            BoardKind::Snowbro2 | BoardKind::Truxton2 | BoardKind::Enmadaio => (4_000_000, 165),
            BoardKind::Bbakraid => (0, 1),
        }
    }

    /// Returns `(numerator, denominator)` of OKI2 native sample rate in Hz (`Batrider` only).
    fn oki2_rate(&self) -> (u64, u64) {
        (3_200_000, 165)
    }

    fn reset(&mut self) {
        self.main_ram.fill(0);
        self.shared_ram.fill(0);
        self.unused_pal_ram.fill(0);
        self.tx_extra_ram.fill(0);
        self.vdp.reset();
        if let Some(ref mut tx) = self.tx {
            tx.reset();
        }
        self.palette_ram.fill(0);
        self.pen_buf.fill(0);
        self.pri_buf.fill(0);

        self.z80_bank = 0;
        self.z80_busreq = false;
        self.z80_cycle_bias = 0;
        self.z80_reset_pending = false;
        self.z80_nmi_line = false;
        self.z80_nmi_edge = false;
        self.soundlatch = [0; 4];
        self.soundlatch0_pending = false;
        self.snd_irq_to_68k = false;
        self.bbakraid_next_z80_irq = BBAKRAID_Z80_IRQ_PERIOD;
        self.bbakraid_z80_irq_pending = false;

        self.ym2151.reset();
        self.oki1.reset();
        self.oki2.reset();
        self.ymz280b.reset();
        if let Some(ref mut gal) = self.oki1_gal {
            gal.reset(&self.oki1_rom);
        }
        if let Some(ref mut gal) = self.oki2_gal {
            gal.reset(&self.oki2_rom);
        }
        self.oki1_simple_bank = 0;
        // Release EEPROM CS/CLK/DI without wiping persistent NVRAM contents.
        self.eeprom.wire(false, false, false);

        self.master_cycle = 0;
        self.line_start_master = 0;
        self.current_scanline = 0;
        self.ym_master_cycle = 0;
        self.ym_sample_rem = 0;
        self.oki1_master_cycle = 0;
        self.oki1_sample_rem = 0;
        self.oki2_master_cycle = 0;
        self.oki2_sample_rem = 0;
        self.ymz_master_cycle = 0;
        self.ymz_sample_rem = 0;
        self.ym_buf.clear();
        self.oki1_buf.clear();
        self.oki2_buf.clear();
        self.ymz_buf.clear();
        self.enmadaio_dial = 0;
    }

    fn catch_up_ym2151(&mut self, target_master: u64) {
        if !self.has_ym2151() || target_master <= self.ym_master_cycle {
            return;
        }
        let delta = target_master - self.ym_master_cycle;
        self.ym_master_cycle = target_master;
        let (num, den) = self.ym_rate();
        let divisor = MASTER_CLOCK_HZ * den;
        self.ym_sample_rem += delta * num;
        let samples = (self.ym_sample_rem / divisor) as usize;
        self.ym_sample_rem %= divisor;
        for _ in 0..samples {
            let (l, r) = self.ym2151.step_sample();
            if self.render_audio_now {
                self.ym_buf.push(l);
                self.ym_buf.push(r);
            }
        }
    }

    fn catch_up_oki1(&mut self, target_master: u64) {
        if !self.has_oki1() || target_master <= self.oki1_master_cycle {
            return;
        }
        let delta = target_master - self.oki1_master_cycle;
        self.oki1_master_cycle = target_master;
        let (num, den) = self.oki1_rate();
        let divisor = MASTER_CLOCK_HZ * den;
        self.oki1_sample_rem += delta * num;
        let samples = (self.oki1_sample_rem / divisor) as usize;
        self.oki1_sample_rem %= divisor;
        if samples == 0 {
            return;
        }
        let rom = if let Some(ref gal) = self.oki1_gal {
            gal.as_slice()
        } else {
            let bank_off = usize::from(self.oki1_simple_bank) * 0x40000;
            if bank_off + 0x40000 <= self.oki1_rom.len() {
                &self.oki1_rom[bank_off..bank_off + 0x40000]
            } else {
                &self.oki1_rom
            }
        };
        for _ in 0..samples {
            let s = self.oki1.step_sample(rom);
            if self.render_audio_now {
                self.oki1_buf.push(s);
            }
        }
    }

    fn catch_up_oki2(&mut self, target_master: u64) {
        if !self.has_oki2() || target_master <= self.oki2_master_cycle {
            return;
        }
        let delta = target_master - self.oki2_master_cycle;
        self.oki2_master_cycle = target_master;
        let (num, den) = self.oki2_rate();
        let divisor = MASTER_CLOCK_HZ * den;
        self.oki2_sample_rem += delta * num;
        let samples = (self.oki2_sample_rem / divisor) as usize;
        self.oki2_sample_rem %= divisor;
        if samples == 0 {
            return;
        }
        let rom = self.oki2_gal.as_ref().map_or(self.oki2_rom.as_slice(), |g| g.as_slice());
        for _ in 0..samples {
            let s = self.oki2.step_sample(rom);
            if self.render_audio_now {
                self.oki2_buf.push(s);
            }
        }
    }

    fn catch_up_ymz280b(&mut self, target_master: u64) {
        if !self.has_ymz280b() || target_master <= self.ymz_master_cycle {
            return;
        }
        let delta = target_master - self.ymz_master_cycle;
        self.ymz_master_cycle = target_master;
        self.ymz_sample_rem += delta * 44_100;
        let samples = (self.ymz_sample_rem / MASTER_CLOCK_HZ) as usize;
        self.ymz_sample_rem %= MASTER_CLOCK_HZ;
        for _ in 0..samples {
            // The board is mono: both YMZ280B outputs go to one speaker (MAME
            // `raizing_batrider.cpp` `bbakraid`), so a sound panned hard to one side still plays.
            let (l, r) = self.ymz280b.step_sample_stereo(&self.ymz_rom);
            if self.render_audio_now {
                self.ymz_buf.push((i32::from(l) + i32::from(r)).clamp(-32768, 32767) as i16);
            }
        }
    }

    fn assert_z80_nmi(&mut self) {
        if !self.z80_nmi_line {
            self.z80_nmi_line = true;
            self.z80_nmi_edge = true;
        }
    }

    fn raizing_oki_bankswitch_w(&mut self, offset: u8, data: u8, master_at: u64) {
        let chip0 = ((offset & 4) >> 2) as usize;
        let slot0 = (offset & 3) as usize;
        let bank0 = data & 0x0F;

        let offset1 = offset.wrapping_add(1);
        let chip1 = ((offset1 & 4) >> 2) as usize;
        let slot1 = (offset1 & 3) as usize;
        let bank1 = (data >> 4) & 0x0F;

        if chip0 == 0 || chip1 == 0 {
            self.catch_up_oki1(master_at);
        }
        if chip0 == 1 || chip1 == 1 {
            self.catch_up_oki2(master_at);
        }

        if chip0 == 0 {
            if let Some(ref mut gal) = self.oki1_gal {
                gal.set_slot(slot0, bank0, &self.oki1_rom);
            }
        } else if let Some(ref mut gal) = self.oki2_gal {
            gal.set_slot(slot0, bank0, &self.oki2_rom);
        }

        if chip1 == 0 {
            if let Some(ref mut gal) = self.oki1_gal {
                gal.set_slot(slot1, bank1, &self.oki1_rom);
            }
        } else if let Some(ref mut gal) = self.oki2_gal {
            gal.set_slot(slot1, bank1, &self.oki2_rom);
        }
    }

    // -----------------------------------------------------------------------
    // Input port builders (all Toaplan / Raizing ports are active-high)
    // -----------------------------------------------------------------------

    fn encode_player_bits(pad: ArcadePad, buttons: u8, start_bit6: bool) -> u8 {
        let mut v = 0u8;
        if pad.has(ArcadePad::UP) {
            v |= 0x01;
        }
        if pad.has(ArcadePad::DOWN) {
            v |= 0x02;
        }
        if pad.has(ArcadePad::LEFT) {
            v |= 0x04;
        }
        if pad.has(ArcadePad::RIGHT) {
            v |= 0x08;
        }
        if pad.has(ArcadePad::BTN1) {
            v |= 0x10;
        }
        if buttons >= 2 && pad.has(ArcadePad::BTN2) {
            v |= 0x20;
        }
        if start_bit6 {
            if pad.has(ArcadePad::START) {
                v |= 0x40;
            }
        } else if buttons >= 3 && pad.has(ArcadePad::BTN3) {
            v |= 0x40;
        }
        v
    }

    fn read_sys_port(&self) -> u8 {
        let p1 = self.input.pads[0];
        let p2 = self.input.pads[1];
        let mut v = 0u8;
        if p1.has(ArcadePad::SERVICE) {
            v |= 0x01;
        }
        if p1.has(ArcadePad::TEST) {
            v |= 0x04;
        }
        if p1.has(ArcadePad::COIN) {
            v |= 0x08;
        }
        if p2.has(ArcadePad::COIN) {
            v |= 0x10;
        }
        if p1.has(ArcadePad::START) {
            v |= 0x20;
        }
        if p2.has(ArcadePad::START) {
            v |= 0x40;
        }
        v
    }

    fn difficulty_bits(&self) -> u8 {
        match self.driver_cfg.difficulty {
            Difficulty::Default | Difficulty::Normal => 0x00,
            Difficulty::Easiest | Difficulty::Easy => 0x01,
            Difficulty::Hard => 0x02,
            Difficulty::Hardest => 0x03,
        }
    }

    fn read_jmpr_port(&self) -> u16 {
        let mut j = self.profile.default_jmpr;
        if !self.profile.allow_region_override || self.driver_cfg.region == Region::Auto {
            return j;
        }
        match self.kind() {
            BoardKind::Sstriker => {
                let code = match self.driver_cfg.region {
                    Region::Japan => 0x0000,
                    Region::Usa => 0x0002,
                    Region::Europe | Region::World | Region::Auto => 0x0004,
                };
                j = (j & !0x000E) | code;
            }
            BoardKind::Bgaregga => {
                let code = match self.driver_cfg.region {
                    Region::Japan => 0x0000,
                    Region::Usa => 0x0002,
                    Region::Europe | Region::World | Region::Auto => 0x0001,
                };
                j = (j & !0x0003) | code;
            }
            BoardKind::Snowbro2 => {
                let code = match self.driver_cfg.region {
                    Region::Japan => 0x0000,
                    Region::Usa => 0x0400,
                    Region::Europe | Region::World | Region::Auto => 0x0800,
                };
                j = (j & !0x1C00) | code;
            }
            BoardKind::Truxton2 => {
                let code = match self.driver_cfg.region {
                    Region::Japan => 0x0000,
                    Region::Usa => 0x0001,
                    Region::Europe | Region::World | Region::Auto => 0x0002,
                };
                j = (j & !0x000F) | code;
            }
            _ => {}
        }
        j
    }

    fn read_dswa(&self) -> u8 {
        let mut dip = self.input.dip_a;
        match self.kind() {
            BoardKind::Sstriker | BoardKind::Kingdmgp => {
                if self.driver_cfg.free_play {
                    dip |= 0x01;
                }
                if self.input.service_active {
                    dip |= 0x04;
                }
            }
            BoardKind::Bgaregga | BoardKind::BgareggaBootleg => {
                if self.driver_cfg.free_play {
                    // When Coin_A == 0x1C (Free Play), bits 5/6/7 become Joystick Mode Normal,
                    // Effect On, Music On.
                    dip = (dip & 0x03) | 0xFC;
                }
                if self.input.service_active {
                    dip |= 0x01;
                }
            }
            BoardKind::Batrider | BoardKind::Bbakraid => {
                if self.driver_cfg.free_play {
                    // When Coin_A == 0x1C (Free Play), bits 6/7 become Sound Effect On, Music On.
                    dip = (dip & 0x01) | 0xDC;
                }
                if self.input.service_active {
                    dip |= 0x01;
                }
            }
            BoardKind::Snowbro2 | BoardKind::Truxton2 => {
                if self.input.service_active {
                    dip |= 0x04;
                }
            }
            BoardKind::Enmadaio => {
                // Default 1C_1C is 0x30 in enmadaio.
                dip ^= 0x30;
            }
        }
        dip
    }

    fn read_dswb(&self) -> u8 {
        let mut dip = self.input.dip_b;
        if self.driver_cfg.difficulty != Difficulty::Default {
            dip = (dip & !0x03) | self.difficulty_bits();
        }
        dip
    }

    // -----------------------------------------------------------------------
    // Batrider / Battle Bakraid DMA handlers
    // -----------------------------------------------------------------------

    fn batrider_textdata_dma(&mut self) {
        if let Some(ref mut tx) = self.tx {
            for i in 0..0x4000 {
                let b0 = self.main_ram[i * 2];
                let b1 = self.main_ram[i * 2 + 1];
                tx.write_gfxram(i, u16::from_be_bytes([b0, b1]), 0xFFFF);
            }
        }
    }

    fn batrider_pal_text_dma(&mut self) {
        for i in 0..0x1A00 {
            let word = u16::from_be_bytes([self.main_ram[i * 2], self.main_ram[i * 2 + 1]]);
            match i {
                0x0000..=0x0FFF => {
                    if let Some(ref mut tx) = self.tx {
                        tx.write_videoram(i, word, 0xFFFF);
                    }
                }
                0x1000..=0x17FF => {
                    self.palette_ram[i - 0x1000] = word;
                }
                0x1800..=0x18FF => {
                    if let Some(ref mut tx) = self.tx {
                        tx.write_lineselect(i - 0x1800, word, 0xFFFF);
                    }
                }
                0x1900..=0x19FF => {
                    if let Some(ref mut tx) = self.tx {
                        tx.write_linescroll(i - 0x1900, word, 0xFFFF);
                    }
                }
                _ => {}
            }
        }
    }

    // -----------------------------------------------------------------------
    // 68000 memory map dispatch
    // -----------------------------------------------------------------------

    fn current_hpos(&self, master_at: u64) -> u32 {
        let elapsed = master_at.saturating_sub(self.line_start_master);
        ((elapsed / 4).min(u64::from(TOTAL_HTOTAL - 1))) as u32
    }

    fn read_m68k_word(&mut self, addr: u32, master_at: u64) -> u16 {
        let a = addr & 0x00FF_FFFE;
        match self.kind() {
            BoardKind::Sstriker
            | BoardKind::Kingdmgp
            | BoardKind::Bgaregga
            | BoardKind::BgareggaBootleg => self.read_raizing_word(a, master_at),
            BoardKind::Batrider => self.read_batrider_word(a, master_at),
            BoardKind::Bbakraid => self.read_bbakraid_word(a, master_at),
            BoardKind::Snowbro2 => self.read_snowbro2_word(a, master_at),
            BoardKind::Truxton2 => self.read_truxton2_word(a, master_at),
            BoardKind::Enmadaio => self.read_enmadaio_word(a, master_at),
        }
    }

    fn write_m68k_word(&mut self, addr: u32, data: u16, mask: u16, master_at: u64) {
        let a = addr & 0x00FF_FFFE;
        match self.kind() {
            BoardKind::Sstriker
            | BoardKind::Kingdmgp
            | BoardKind::Bgaregga
            | BoardKind::BgareggaBootleg => self.write_raizing_word(a, data, mask),
            BoardKind::Batrider => self.write_batrider_word(a, data, mask),
            BoardKind::Bbakraid => self.write_bbakraid_word(a, data, mask),
            BoardKind::Snowbro2 => self.write_snowbro2_word(a, data, mask, master_at),
            BoardKind::Truxton2 => self.write_truxton2_word(a, data, mask, master_at),
            BoardKind::Enmadaio => self.write_enmadaio_word(a, data, mask, master_at),
        }
    }

    #[inline(always)]
    fn read_rom_word(&self, a: u32) -> u16 {
        let idx = a as usize;
        if idx + 1 < self.main_rom.len() {
            u16::from_be_bytes([self.main_rom[idx], self.main_rom[idx + 1]])
        } else {
            0xFFFF
        }
    }

    #[inline(always)]
    fn read_ram_word(&self, off: usize) -> u16 {
        u16::from_be_bytes([self.main_ram[off], self.main_ram[off + 1]])
    }

    #[inline(always)]
    fn write_ram_word(&mut self, off: usize, data: u16, mask: u16) {
        if (mask & 0xFF00) != 0 {
            self.main_ram[off] = (data >> 8) as u8;
        }
        if (mask & 0x00FF) != 0 {
            self.main_ram[off + 1] = data as u8;
        }
    }

    fn read_raizing_word(&mut self, a: u32, master_at: u64) -> u16 {
        let rom_limit = if self.kind() == BoardKind::Sstriker { 0x07_FFFF } else { 0x0F_FFFF };
        if a <= rom_limit {
            return self.read_rom_word(a);
        }
        match a {
            0x10_0000..=0x10_FFFF => self.read_ram_word((a - 0x10_0000) as usize),
            0x21_8000..=0x21_BFFF => {
                let idx = ((a - 0x21_8000) >> 1) as usize;
                u16::from(self.shared_ram[idx])
            }
            0x21_C020 => u16::from(Self::encode_player_bits(self.input.pads[0], 3, false)),
            0x21_C024 => u16::from(Self::encode_player_bits(self.input.pads[1], 3, false)),
            0x21_C028 => u16::from(self.read_sys_port()),
            0x21_C02C => u16::from(self.read_dswa()),
            0x21_C030 => u16::from(self.read_dswb()),
            0x21_C034 => self.read_jmpr_port(),
            0x21_C03C => Gp9001::vdpcount_r(self.current_scanline, self.current_hpos(master_at)),
            0x30_0000..=0x30_000F => self.vdp.read(a & 0x0E, self.current_scanline),
            0x40_0000..=0x40_0FFF => self.palette_ram[((a - 0x40_0000) >> 1) as usize],
            0x40_1000..=0x40_17FF => self.unused_pal_ram[((a - 0x40_1000) >> 1) as usize],
            0x50_0000..=0x50_1FFF => {
                self.tx.as_ref().map_or(0, |tx| tx.read_videoram(((a - 0x50_0000) >> 1) as usize))
            }
            0x50_2000..=0x50_2FFF => {
                self.tx.as_ref().map_or(0, |tx| tx.read_lineselect(((a - 0x50_2000) >> 1) as usize))
            }
            0x50_3000..=0x50_31FF => {
                self.tx.as_ref().map_or(0, |tx| tx.read_linescroll(((a - 0x50_3000) >> 1) as usize))
            }
            0x50_3200..=0x50_3FFF => self.tx_extra_ram[((a - 0x50_3200) >> 1) as usize],
            _ => 0xFFFF,
        }
    }

    fn write_raizing_word(&mut self, a: u32, data: u16, mask: u16) {
        match a {
            0x10_0000..=0x10_FFFF => self.write_ram_word((a - 0x10_0000) as usize, data, mask),
            0x21_8000..=0x21_BFFF => {
                if (mask & 0x00FF) != 0 {
                    let idx = ((a - 0x21_8000) >> 1) as usize;
                    self.shared_ram[idx] = data as u8;
                }
            }
            0x21_C01C => {
                if (mask & 0x00FF) != 0 && self.kind() == BoardKind::Kingdmgp {
                    self.oki1_simple_bank = ((data >> 4) & 1) as u8;
                }
            }
            0x30_0000..=0x30_000F => self.vdp.write(a & 0x0E, data, mask),
            0x40_0000..=0x40_0FFF => {
                let idx = ((a - 0x40_0000) >> 1) as usize;
                self.palette_ram[idx] = (self.palette_ram[idx] & !mask) | (data & mask);
            }
            0x40_1000..=0x40_17FF => {
                let idx = ((a - 0x40_1000) >> 1) as usize;
                self.unused_pal_ram[idx] = (self.unused_pal_ram[idx] & !mask) | (data & mask);
            }
            0x50_0000..=0x50_1FFF => {
                if let Some(ref mut tx) = self.tx {
                    tx.write_videoram(((a - 0x50_0000) >> 1) as usize, data, mask);
                }
            }
            0x50_2000..=0x50_2FFF => {
                if let Some(ref mut tx) = self.tx {
                    tx.write_lineselect(((a - 0x50_2000) >> 1) as usize, data, mask);
                }
            }
            0x50_3000..=0x50_31FF => {
                if let Some(ref mut tx) = self.tx {
                    tx.write_linescroll(((a - 0x50_3000) >> 1) as usize, data, mask);
                }
            }
            0x50_3200..=0x50_3FFF => {
                let idx = ((a - 0x50_3200) >> 1) as usize;
                self.tx_extra_ram[idx] = (self.tx_extra_ram[idx] & !mask) | (data & mask);
            }
            0x60_0000
                if matches!(self.kind(), BoardKind::Bgaregga | BoardKind::BgareggaBootleg)
                    && (mask & 0x00FF) != 0 =>
            {
                self.soundlatch[0] = data as u8;
                self.soundlatch0_pending = true;
            }
            _ => {}
        }
    }

    fn read_batrider_word(&mut self, a: u32, master_at: u64) -> u16 {
        match a {
            0x00_0000..=0x1F_FFFF => self.read_rom_word(a),
            0x20_0000..=0x20_FFFF => self.read_ram_word((a - 0x20_0000) as usize),
            0x30_0000..=0x37_FFFF => {
                let idx = ((a - 0x30_0000) >> 1) as usize;
                u16::from(self.audio_rom.get(idx).copied().unwrap_or(0xFF))
            }
            0x40_0000..=0x40_000F => self.vdp.read((a & 0x0E) ^ 0x0C, self.current_scanline),
            0x50_0000 => {
                let lo = Self::encode_player_bits(self.input.pads[0], 3, false);
                let hi = Self::encode_player_bits(self.input.pads[1], 3, false);
                (u16::from(hi) << 8) | u16::from(lo)
            }
            0x50_0002 => u16::from(self.read_sys_port()),
            0x50_0004 => (u16::from(self.read_dswb()) << 8) | u16::from(self.read_dswa()),
            0x50_0006 => Gp9001::vdpcount_r(self.current_scanline, self.current_hpos(master_at)),
            0x50_0008 => u16::from(self.soundlatch[2]),
            0x50_000A => u16::from(self.soundlatch[3]),
            0x50_000C => u16::from(self.z80_busreq),
            _ => 0xFFFF,
        }
    }

    fn write_batrider_word(&mut self, a: u32, data: u16, mask: u16) {
        match a {
            0x20_0000..=0x20_FFFF => self.write_ram_word((a - 0x20_0000) as usize, data, mask),
            0x40_0000..=0x40_000F => self.vdp.write((a & 0x0E) ^ 0x0C, data, mask),
            0x50_0020 => {
                if (mask & 0x00FF) != 0 {
                    self.soundlatch[0] = data as u8;
                    self.assert_z80_nmi();
                }
            }
            0x50_0022 => {
                if (mask & 0x00FF) != 0 {
                    self.soundlatch[1] = data as u8;
                    self.assert_z80_nmi();
                }
            }
            0x50_0026 => {
                self.snd_irq_to_68k = false;
            }
            0x50_0060 => {
                if (mask & 0x00FF) != 0 {
                    self.z80_busreq = (data & 0x01) != 0;
                }
            }
            0x50_0080 => self.batrider_textdata_dma(),
            0x50_0082 => self.batrider_pal_text_dma(),
            0x50_00C0..=0x50_00CF if (mask & 0x00FF) != 0 => {
                let slot = ((a - 0x50_00C0) >> 1) as usize;
                self.vdp.set_object_bank(slot, data as u8);
            }
            _ => {}
        }
    }

    fn read_bbakraid_word(&mut self, a: u32, master_at: u64) -> u16 {
        match a {
            0x00_0000..=0x1F_FFFF => self.read_rom_word(a),
            0x20_0000..=0x20_FFFF => self.read_ram_word((a - 0x20_0000) as usize),
            0x30_0000..=0x33_FFFF => {
                let idx = ((a - 0x30_0000) >> 1) as usize;
                u16::from(self.audio_rom.get(idx).copied().unwrap_or(0xFF))
            }
            0x40_0000..=0x40_000F => self.vdp.read((a & 0x0E) ^ 0x0C, self.current_scanline),
            0x50_0000 => {
                let lo = Self::encode_player_bits(self.input.pads[0], 3, false);
                let hi = Self::encode_player_bits(self.input.pads[1], 3, false);
                (u16::from(hi) << 8) | u16::from(lo)
            }
            0x50_0002 => u16::from(self.read_sys_port()),
            0x50_0004 => (u16::from(self.read_dswb()) << 8) | u16::from(self.read_dswa()),
            0x50_0006 => Gp9001::vdpcount_r(self.current_scanline, self.current_hpos(master_at)),
            0x50_0010 => u16::from(self.soundlatch[2]),
            0x50_0012 => u16::from(self.soundlatch[3]),
            0x50_0018 => ((u16::from(self.eeprom.output())) << 4) | u16::from(self.z80_busreq),
            _ => 0xFFFF,
        }
    }

    fn write_bbakraid_word(&mut self, a: u32, data: u16, mask: u16) {
        match a {
            0x20_0000..=0x20_FFFF => self.write_ram_word((a - 0x20_0000) as usize, data, mask),
            0x40_0000..=0x40_000F => self.vdp.write((a & 0x0E) ^ 0x0C, data, mask),
            0x50_0014 => {
                if (mask & 0x00FF) != 0 {
                    self.soundlatch[0] = data as u8;
                    self.assert_z80_nmi();
                }
            }
            0x50_0016 => {
                if (mask & 0x00FF) != 0 {
                    self.soundlatch[1] = data as u8;
                    self.assert_z80_nmi();
                }
            }
            0x50_001C => {
                self.snd_irq_to_68k = false;
            }
            0x50_001E => {
                if (mask & 0x00FF) != 0 {
                    let b = data as u8;
                    self.eeprom.wire((b & 0x01) != 0, (b & 0x08) != 0, (b & 0x04) != 0);
                    self.z80_busreq = (b & 0x10) != 0;
                }
            }
            0x50_0080 => self.batrider_textdata_dma(),
            0x50_0082 => self.batrider_pal_text_dma(),
            0x50_00C0..=0x50_00CF if (mask & 0x00FF) != 0 => {
                let slot = ((a - 0x50_00C0) >> 1) as usize;
                self.vdp.set_object_bank(slot, data as u8);
            }
            _ => {}
        }
    }

    fn read_snowbro2_word(&mut self, a: u32, master_at: u64) -> u16 {
        match a {
            0x00_0000..=0x07_FFFF => self.read_rom_word(a),
            0x10_0000..=0x10_FFFF => self.read_ram_word((a - 0x10_0000) as usize),
            0x30_0000..=0x30_000F => self.vdp.read(a & 0x0E, self.current_scanline),
            0x40_0000..=0x40_0FFF => self.palette_ram[((a - 0x40_0000) >> 1) as usize],
            0x50_0000..=0x50_0003 => {
                self.catch_up_ym2151(master_at);
                u16::from(self.ym2151.read_port(((a >> 1) & 1) as u8))
            }
            0x60_0000 => {
                self.catch_up_oki1(master_at);
                u16::from(self.oki1.read_status())
            }
            0x70_0000 => self.read_jmpr_port(),
            0x70_0004 => u16::from(self.read_dswa()),
            0x70_0008 => u16::from(self.read_dswb()),
            0x70_000C => u16::from(Self::encode_player_bits(self.input.pads[0], 2, false)),
            0x70_0010 => u16::from(Self::encode_player_bits(self.input.pads[1], 2, false)),
            0x70_0014 => u16::from(Self::encode_player_bits(self.input.pads[2], 2, true)),
            0x70_0018 => u16::from(Self::encode_player_bits(self.input.pads[3], 2, true)),
            0x70_001C => u16::from(self.read_sys_port()),
            _ => 0xFFFF,
        }
    }

    fn write_snowbro2_word(&mut self, a: u32, data: u16, mask: u16, master_at: u64) {
        match a {
            0x10_0000..=0x10_FFFF => self.write_ram_word((a - 0x10_0000) as usize, data, mask),
            0x30_0000..=0x30_000F => self.vdp.write(a & 0x0E, data, mask),
            0x40_0000..=0x40_0FFF => {
                let idx = ((a - 0x40_0000) >> 1) as usize;
                self.palette_ram[idx] = (self.palette_ram[idx] & !mask) | (data & mask);
            }
            0x50_0000..=0x50_0003 => {
                if (mask & 0x00FF) != 0 {
                    self.catch_up_ym2151(master_at);
                    self.ym2151.write_port(((a >> 1) & 1) as u8, data as u8);
                }
            }
            0x60_0000 => {
                if (mask & 0x00FF) != 0 {
                    self.catch_up_oki1(master_at);
                    let bank_off = usize::from(self.oki1_simple_bank) * 0x40000;
                    let rom = if bank_off + 0x40000 <= self.oki1_rom.len() {
                        &self.oki1_rom[bank_off..bank_off + 0x40000]
                    } else {
                        &self.oki1_rom
                    };
                    self.oki1.write(data as u8, rom);
                }
            }
            0x70_0030 if (mask & 0x00FF) != 0 => {
                self.catch_up_oki1(master_at);
                self.oki1_simple_bank = (data & 1) as u8;
            }
            _ => {}
        }
    }

    fn read_truxton2_word(&mut self, a: u32, master_at: u64) -> u16 {
        match a {
            0x00_0000..=0x07_FFFF => self.read_rom_word(a),
            0x10_0000..=0x10_FFFF => self.read_ram_word((a - 0x10_0000) as usize),
            0x20_0000..=0x20_000F => self.vdp.read(a & 0x0E, self.current_scanline),
            0x30_0000..=0x30_0FFF => self.palette_ram[((a - 0x30_0000) >> 1) as usize],
            0x40_0000..=0x40_1FFF => {
                self.tx.as_ref().map_or(0, |tx| tx.read_videoram(((a - 0x40_0000) >> 1) as usize))
            }
            0x40_2000..=0x40_2FFF => {
                self.tx.as_ref().map_or(0, |tx| tx.read_lineselect(((a - 0x40_2000) >> 1) as usize))
            }
            0x40_3000..=0x40_31FF => {
                self.tx.as_ref().map_or(0, |tx| tx.read_linescroll(((a - 0x40_3000) >> 1) as usize))
            }
            0x40_3200..=0x40_3FFF => self.tx_extra_ram[((a - 0x40_3200) >> 1) as usize],
            0x50_0000..=0x50_FFFF => {
                self.tx.as_ref().map_or(0, |tx| tx.read_gfxram(((a - 0x50_0000) >> 1) as usize))
            }
            0x60_0000 => Gp9001::vdpcount_r(self.current_scanline, self.current_hpos(master_at)),
            0x70_0000 => u16::from(self.read_dswa()),
            0x70_0002 => u16::from(self.read_dswb()),
            0x70_0004 => self.read_jmpr_port(),
            0x70_0006 => u16::from(Self::encode_player_bits(self.input.pads[0], 3, false)),
            0x70_0008 => u16::from(Self::encode_player_bits(self.input.pads[1], 3, false)),
            0x70_000A => u16::from(self.read_sys_port()),
            0x70_0010 => {
                self.catch_up_oki1(master_at);
                u16::from(self.oki1.read_status())
            }
            0x70_0014..=0x70_0017 => {
                self.catch_up_ym2151(master_at);
                u16::from(self.ym2151.read_port(((a >> 1) & 1) as u8))
            }
            _ => 0xFFFF,
        }
    }

    fn write_truxton2_word(&mut self, a: u32, data: u16, mask: u16, master_at: u64) {
        match a {
            0x10_0000..=0x10_FFFF => self.write_ram_word((a - 0x10_0000) as usize, data, mask),
            0x20_0000..=0x20_000F => self.vdp.write(a & 0x0E, data, mask),
            0x30_0000..=0x30_0FFF => {
                let idx = ((a - 0x30_0000) >> 1) as usize;
                self.palette_ram[idx] = (self.palette_ram[idx] & !mask) | (data & mask);
            }
            0x40_0000..=0x40_1FFF => {
                if let Some(ref mut tx) = self.tx {
                    tx.write_videoram(((a - 0x40_0000) >> 1) as usize, data, mask);
                }
            }
            0x40_2000..=0x40_2FFF => {
                if let Some(ref mut tx) = self.tx {
                    tx.write_lineselect(((a - 0x40_2000) >> 1) as usize, data, mask);
                }
            }
            0x40_3000..=0x40_31FF => {
                if let Some(ref mut tx) = self.tx {
                    tx.write_linescroll(((a - 0x40_3000) >> 1) as usize, data, mask);
                }
            }
            0x40_3200..=0x40_3FFF => {
                let idx = ((a - 0x40_3200) >> 1) as usize;
                self.tx_extra_ram[idx] = (self.tx_extra_ram[idx] & !mask) | (data & mask);
            }
            0x50_0000..=0x50_FFFF => {
                if let Some(ref mut tx) = self.tx {
                    tx.write_gfxram(((a - 0x50_0000) >> 1) as usize, data, mask);
                }
            }
            0x70_0010 => {
                if (mask & 0x00FF) != 0 {
                    self.catch_up_oki1(master_at);
                    self.oki1.write(data as u8, &self.oki1_rom);
                }
            }
            0x70_0014..=0x70_0017 if (mask & 0x00FF) != 0 => {
                self.catch_up_ym2151(master_at);
                self.ym2151.write_port(((a >> 1) & 1) as u8, data as u8);
            }
            _ => {}
        }
    }

    fn read_enmadaio_word(&mut self, a: u32, master_at: u64) -> u16 {
        match a {
            0x00_0000..=0x07_FFFF => self.read_rom_word(a),
            0x10_0000..=0x10_FFFF => self.read_ram_word((a - 0x10_0000) as usize),
            0x20_0000..=0x20_000F => self.vdp.read(a & 0x0E, self.current_scanline),
            0x30_0000..=0x30_0FFF => self.palette_ram[((a - 0x30_0000) >> 1) as usize],
            0x40_0000..=0x40_0003 => {
                self.catch_up_ym2151(master_at);
                u16::from(self.ym2151.read_port(((a >> 1) & 1) as u8))
            }
            0x50_0000 => {
                self.catch_up_oki1(master_at);
                u16::from(self.oki1.read_status())
            }
            0x70_0000 => Gp9001::vdpcount_r(self.current_scanline, self.current_hpos(master_at)),
            0x70_0004 => u16::from(self.read_dswa()),
            0x70_000C => 0xFFFF,
            0x70_0010 => {
                let mut v = 0xFFCFu16;
                if self.input.pads[0].has(ArcadePad::BTN1) {
                    v |= 0x0010;
                }
                if self.input.pads[0].has(ArcadePad::BTN2) {
                    v |= 0x0020;
                }
                v
            }
            0x70_0014 => 0xFFBB, // Bits 2 and 6 active-low hardware status OK
            0x70_0018 => u16::from(self.read_sys_port()),
            0x70_001C => 0xFF00 | u16::from(self.enmadaio_dial),
            _ => 0xFFFF,
        }
    }

    fn write_enmadaio_word(&mut self, a: u32, data: u16, mask: u16, master_at: u64) {
        match a {
            0x10_0000..=0x10_FFFF => self.write_ram_word((a - 0x10_0000) as usize, data, mask),
            0x20_0000..=0x20_000F => self.vdp.write(a & 0x0E, data, mask),
            0x30_0000..=0x30_0FFF => {
                let idx = ((a - 0x30_0000) >> 1) as usize;
                self.palette_ram[idx] = (self.palette_ram[idx] & !mask) | (data & mask);
            }
            0x40_0000..=0x40_0003 => {
                if (mask & 0x00FF) != 0 {
                    self.catch_up_ym2151(master_at);
                    self.ym2151.write_port(((a >> 1) & 1) as u8, data as u8);
                }
            }
            0x50_0000 => {
                if (mask & 0x00FF) != 0 {
                    self.catch_up_oki1(master_at);
                    let bank_off = usize::from(self.oki1_simple_bank) * 0x40000;
                    let rom = if bank_off + 0x40000 <= self.oki1_rom.len() {
                        &self.oki1_rom[bank_off..bank_off + 0x40000]
                    } else {
                        &self.oki1_rom
                    };
                    self.oki1.write(data as u8, rom);
                }
            }
            0x70_0020 => {
                let bank = data & mask;
                if bank < 0x60 {
                    self.catch_up_oki1(master_at);
                    self.oki1_simple_bank = bank as u8;
                }
            }
            _ => {}
        }
    }

    fn render_rgba(&mut self, fb: &mut Framebuffer) {
        self.vdp.render(&self.gp9001_gfx, &mut self.pen_buf, &mut self.pri_buf);
        if let Some(ref tx) = self.tx {
            tx.draw(&self.text_rom, &mut self.pen_buf);
        }

        let dst = fb.rgba_mut();
        for (i, &pen) in self.pen_buf.iter().enumerate() {
            let word = self.palette_ram[usize::from(pen & 0x07FF)];
            let r = pal5bit((word & 0x001F) as u8);
            let g = pal5bit(((word >> 5) & 0x001F) as u8);
            let b = pal5bit(((word >> 10) & 0x001F) as u8);
            let off = i * 4;
            dst[off] = r;
            dst[off + 1] = g;
            dst[off + 2] = b;
            dst[off + 3] = 0xFF;
        }
    }
}

/// 68000 bus adapter borrowing [`RaizingState`].
struct M68kBusView<'a> {
    st: &'a mut RaizingState,
    m68k_clock_hz: u64,
}

impl M68kBusView<'_> {
    #[inline(always)]
    fn master_at(&self, cpu_cycle: u64) -> u64 {
        ((u128::from(cpu_cycle) * u128::from(MASTER_CLOCK_HZ)) / u128::from(self.m68k_clock_hz))
            as u64
    }
}

impl M68kBus for M68kBusView<'_> {
    fn read_byte(&mut self, addr: u32, at: u64) -> u8 {
        let master = self.master_at(at);
        let word = self.st.read_m68k_word(addr & !1, master);
        if (addr & 1) == 0 { (word >> 8) as u8 } else { word as u8 }
    }

    fn read_word(&mut self, addr: u32, at: u64) -> u16 {
        let master = self.master_at(at);
        self.st.read_m68k_word(addr, master)
    }

    fn write_byte(&mut self, addr: u32, val: u8, at: u64) {
        let master = self.master_at(at);
        if (addr & 1) == 0 {
            self.st.write_m68k_word(addr & !1, u16::from(val) << 8, 0xFF00, master);
        } else {
            self.st.write_m68k_word(addr & !1, u16::from(val), 0x00FF, master);
        }
    }

    fn write_word(&mut self, addr: u32, val: u16, at: u64) {
        let master = self.master_at(at);
        self.st.write_m68k_word(addr, val, 0xFFFF, master);
    }

    fn ipl(&mut self, _at: u64) -> u8 {
        self.st.current_m68k_ipl()
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.st.current_m68k_ipl() != 0 { at } else { u64::MAX }
    }

    fn reset_peripherals(&mut self, _at: u64) {
        if self.st.has_z80() {
            self.st.z80_reset_pending = true;
        }
    }

    #[inline(always)]
    fn write_may_affect_ipl(&self, addr: u32) -> bool {
        let a = addr & 0x00FF_FFFF;
        // Plain work RAM never changes IPL; VDP / I/O registers may clear VINT or sound IRQ.
        match self.st.kind() {
            BoardKind::Batrider | BoardKind::Bbakraid => a >= 0x40_0000,
            _ => a >= 0x20_0000,
        }
    }

    #[inline(always)]
    fn read_is_pure(&self, addr: u32) -> bool {
        let a = addr & 0x00FF_FFFF;
        match self.st.kind() {
            BoardKind::Batrider | BoardKind::Bbakraid => a < 0x21_0000,
            BoardKind::Sstriker => a < 0x08_0000 || (0x10_0000..=0x10_FFFF).contains(&a),
            BoardKind::Kingdmgp | BoardKind::Bgaregga | BoardKind::BgareggaBootleg => a < 0x11_0000,
            BoardKind::Snowbro2 | BoardKind::Truxton2 | BoardKind::Enmadaio => {
                a < 0x08_0000 || (0x10_0000..=0x10_FFFF).contains(&a)
            }
        }
    }
}

/// Z80 audio CPU bus adapter borrowing [`RaizingState`].
struct Z80BusView<'a> {
    st: &'a mut RaizingState,
    z80_num: u64,
    z80_den: u64,
}

impl Z80BusView<'_> {
    #[inline(always)]
    fn master_at(&self, z80_cycle: u64) -> u64 {
        let wall_z80 = z80_cycle.saturating_add(self.st.z80_cycle_bias);
        ((u128::from(wall_z80) * u128::from(self.z80_den)) / u128::from(self.z80_num)) as u64
    }
}

impl Z80Bus for Z80BusView<'_> {
    fn read(&mut self, address: u16, at: u64) -> u8 {
        match self.st.kind() {
            BoardKind::Sstriker | BoardKind::Kingdmgp => match address {
                0x0000..=0xBFFF => {
                    self.st.audio_rom.get(usize::from(address)).copied().unwrap_or(0xFF)
                }
                0xC000..=0xDFFF => self.st.shared_ram[usize::from(address - 0xC000)],
                0xE000..=0xE001 => {
                    let master = self.master_at(at);
                    self.st.catch_up_ym2151(master);
                    self.st.ym2151.read_port((address & 1) as u8)
                }
                0xE004 => {
                    let master = self.master_at(at);
                    self.st.catch_up_oki1(master);
                    self.st.oki1.read_status()
                }
                _ => 0xFF,
            },
            BoardKind::Bgaregga | BoardKind::BgareggaBootleg => match address {
                0x0000..=0x7FFF => {
                    self.st.audio_rom.get(usize::from(address)).copied().unwrap_or(0xFF)
                }
                0x8000..=0xBFFF => {
                    let bank = usize::from(self.st.z80_bank & 0x07);
                    let idx = bank * 0x4000 + usize::from(address - 0x8000);
                    self.st.audio_rom.get(idx).copied().unwrap_or(0xFF)
                }
                0xC000..=0xDFFF => self.st.shared_ram[usize::from(address - 0xC000)],
                0xE000..=0xE001 => {
                    let master = self.master_at(at);
                    self.st.catch_up_ym2151(master);
                    self.st.ym2151.read_port((address & 1) as u8)
                }
                0xE004 => {
                    let master = self.master_at(at);
                    self.st.catch_up_oki1(master);
                    self.st.oki1.read_status()
                }
                0xE01C => self.st.soundlatch[0],
                0xE01D => u8::from(!self.st.soundlatch0_pending),
                _ => 0xFF,
            },
            BoardKind::Batrider => match address {
                0x0000..=0x7FFF => {
                    self.st.audio_rom.get(usize::from(address)).copied().unwrap_or(0xFF)
                }
                0x8000..=0xBFFF => {
                    let bank = usize::from(self.st.z80_bank & 0x0F);
                    let idx = bank * 0x4000 + usize::from(address - 0x8000);
                    self.st.audio_rom.get(idx).copied().unwrap_or(0xFF)
                }
                0xC000..=0xDFFF => self.st.shared_ram[usize::from(address - 0xC000)],
                _ => 0xFF,
            },
            BoardKind::Bbakraid => match address {
                0x0000..=0xBFFF => {
                    self.st.audio_rom.get(usize::from(address)).copied().unwrap_or(0xFF)
                }
                0xC000..=0xFFFF => self.st.shared_ram[usize::from(address - 0xC000)],
            },
            _ => 0xFF,
        }
    }

    fn write(&mut self, address: u16, value: u8, at: u64) {
        match self.st.kind() {
            BoardKind::Sstriker | BoardKind::Kingdmgp => match address {
                0xC000..=0xDFFF => self.st.shared_ram[usize::from(address - 0xC000)] = value,
                0xE000..=0xE001 => {
                    let master = self.master_at(at);
                    self.st.catch_up_ym2151(master);
                    self.st.ym2151.write_port((address & 1) as u8, value);
                }
                0xE004 => {
                    let master = self.master_at(at);
                    self.st.catch_up_oki1(master);
                    let bank_off = usize::from(self.st.oki1_simple_bank) * 0x40000;
                    let rom = if bank_off + 0x40000 <= self.st.oki1_rom.len() {
                        &self.st.oki1_rom[bank_off..bank_off + 0x40000]
                    } else {
                        &self.st.oki1_rom
                    };
                    self.st.oki1.write(value, rom);
                }
                _ => {}
            },
            BoardKind::Bgaregga | BoardKind::BgareggaBootleg => match address {
                0xC000..=0xDFFF => self.st.shared_ram[usize::from(address - 0xC000)] = value,
                0xE000..=0xE001 => {
                    let master = self.master_at(at);
                    self.st.catch_up_ym2151(master);
                    self.st.ym2151.write_port((address & 1) as u8, value);
                }
                0xE004 => {
                    let master = self.master_at(at);
                    self.st.catch_up_oki1(master);
                    let rom = self
                        .st
                        .oki1_gal
                        .as_ref()
                        .map_or(self.st.oki1_rom.as_slice(), |g| g.as_slice());
                    self.st.oki1.write(value, rom);
                }
                0xE006..=0xE008 => {
                    let master = self.master_at(at);
                    self.st.raizing_oki_bankswitch_w((address - 0xE006) as u8, value, master);
                }
                0xE00A => {
                    self.st.z80_bank = value & 0x0F;
                }
                0xE00C => {
                    self.st.soundlatch0_pending = false;
                }
                _ => {}
            },
            BoardKind::Batrider => {
                if (0xC000..=0xDFFF).contains(&address) {
                    self.st.shared_ram[usize::from(address - 0xC000)] = value;
                }
            }
            BoardKind::Bbakraid if address >= 0xC000 => {
                self.st.shared_ram[usize::from(address - 0xC000)] = value;
            }
            _ => {}
        }
    }

    fn input(&mut self, port: u16, at: u64) -> u8 {
        let p = (port & 0xFF) as u8;
        match self.st.kind() {
            BoardKind::Batrider => match p {
                0x48 => self.st.soundlatch[0],
                0x4A => self.st.soundlatch[1],
                0x80..=0x81 => {
                    let master = self.master_at(at);
                    self.st.catch_up_ym2151(master);
                    self.st.ym2151.read_port(p & 1)
                }
                0x82 => {
                    let master = self.master_at(at);
                    self.st.catch_up_oki1(master);
                    self.st.oki1.read_status()
                }
                0x84 => {
                    let master = self.master_at(at);
                    self.st.catch_up_oki2(master);
                    self.st.oki2.read_status()
                }
                _ => 0xFF,
            },
            BoardKind::Bbakraid => match p {
                0x48 => self.st.soundlatch[0],
                0x4A => self.st.soundlatch[1],
                0x80..=0x81 => {
                    let master = self.master_at(at);
                    self.st.catch_up_ymz280b(master);
                    self.st.ymz280b.read_port(p & 1, &self.st.ymz_rom)
                }
                _ => 0xFF,
            },
            _ => 0xFF,
        }
    }

    fn output(&mut self, port: u16, value: u8, at: u64) -> u32 {
        let p = (port & 0xFF) as u8;
        match self.st.kind() {
            BoardKind::Batrider => match p {
                0x40 => self.st.soundlatch[2] = value,
                0x42 => self.st.soundlatch[3] = value,
                0x44 => self.st.snd_irq_to_68k = true,
                0x46 => self.st.z80_nmi_line = false,
                0x80..=0x81 => {
                    let master = self.master_at(at);
                    self.st.catch_up_ym2151(master);
                    self.st.ym2151.write_port(p & 1, value);
                }
                0x82 => {
                    let master = self.master_at(at);
                    self.st.catch_up_oki1(master);
                    let rom = self
                        .st
                        .oki1_gal
                        .as_ref()
                        .map_or(self.st.oki1_rom.as_slice(), |g| g.as_slice());
                    self.st.oki1.write(value, rom);
                }
                0x84 => {
                    let master = self.master_at(at);
                    self.st.catch_up_oki2(master);
                    let rom = self
                        .st
                        .oki2_gal
                        .as_ref()
                        .map_or(self.st.oki2_rom.as_slice(), |g| g.as_slice());
                    self.st.oki2.write(value, rom);
                }
                0x88 => self.st.z80_bank = value & 0x0F,
                0xC0..=0xC6 => {
                    let master = self.master_at(at);
                    self.st.raizing_oki_bankswitch_w(p - 0xC0, value, master);
                }
                _ => {}
            },
            BoardKind::Bbakraid => match p {
                0x40 => self.st.soundlatch[2] = value,
                0x42 => self.st.soundlatch[3] = value,
                0x44 => self.st.snd_irq_to_68k = true,
                0x46 => self.st.z80_nmi_line = false,
                0x80..=0x81 => {
                    let master = self.master_at(at);
                    self.st.catch_up_ymz280b(master);
                    self.st.ymz280b.write_port(p & 1, value);
                }
                _ => {}
            },
            _ => {}
        }
        0
    }

    fn int(&mut self, at: u64) -> bool {
        match self.st.kind() {
            BoardKind::Bgaregga | BoardKind::BgareggaBootleg => self.st.soundlatch0_pending,
            BoardKind::Bbakraid => {
                if at >= self.st.bbakraid_next_z80_irq {
                    let periods =
                        (at - self.st.bbakraid_next_z80_irq) / BBAKRAID_Z80_IRQ_PERIOD + 1;
                    self.st.bbakraid_next_z80_irq += periods * BBAKRAID_Z80_IRQ_PERIOD;
                    self.st.bbakraid_z80_irq_pending = true;
                }
                self.st.bbakraid_z80_irq_pending
            }
            _ => false,
        }
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        match self.st.kind() {
            BoardKind::Bgaregga | BoardKind::BgareggaBootleg => {
                if self.st.soundlatch0_pending {
                    at
                } else {
                    u64::MAX
                }
            }
            BoardKind::Bbakraid => {
                if self.st.bbakraid_z80_irq_pending {
                    at
                } else {
                    self.st.bbakraid_next_z80_irq
                }
            }
            _ => u64::MAX,
        }
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        if self.st.kind() == BoardKind::Bbakraid {
            self.st.bbakraid_z80_irq_pending = false;
        }
        0xFF
    }

    fn nmi(&mut self, _at: u64) -> bool {
        if self.st.z80_nmi_edge {
            self.st.z80_nmi_edge = false;
            true
        } else {
            false
        }
    }

    fn next_nmi(&mut self, at: u64) -> u64 {
        if self.st.z80_nmi_edge { at } else { u64::MAX }
    }
}

/// Complete Toaplan 2 / Raizing GP9001 arcade board driver.
pub struct RaizingBoard {
    desc: &'static RomSetDesc,
    m68k: M68kCpu,
    z80: Z80Cpu,
    state: RaizingState,
    fb: Framebuffer,
    mixer: AudioMixer,
    audio_sample_rem: u64,
    frame_count: u64,
}

impl RaizingBoard {
    /// Creates and initializes a Toaplan 2 / Raizing GP9001 board from a loaded ROM set.
    ///
    /// # Errors
    /// Returns an error if required ROM regions (`maincpu`, `gp9001`) are missing.
    pub fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let profile = profile_for(rom_set.desc.shortname);
        let main_rom = rom_set.require_region("maincpu")?.to_vec();
        let gp9001_raw = rom_set.require_region("gp9001")?;
        let gp9001_gfx = Gp9001Gfx::decode(gp9001_raw);

        let audio_rom = rom_set.region("audiocpu").map(ToOwned::to_owned).unwrap_or_default();
        let text_rom = rom_set.region("text").map(ToOwned::to_owned).unwrap_or_default();
        let oki1_rom = rom_set
            .region("oki1")
            .or_else(|| rom_set.region("oki"))
            .map(ToOwned::to_owned)
            .unwrap_or_default();
        let oki2_rom = rom_set.region("oki2").map(ToOwned::to_owned).unwrap_or_default();
        let ymz_rom = rom_set.region("ymz").map(ToOwned::to_owned).unwrap_or_default();

        let (use_sprite_buf, use_bank_cb) = match profile.kind {
            BoardKind::Batrider | BoardKind::Bbakraid => (false, true),
            _ => (true, false),
        };
        let vdp = Gp9001::new(use_sprite_buf, use_bank_cb);

        let tx = match profile.kind {
            BoardKind::Sstriker | BoardKind::Kingdmgp | BoardKind::Bgaregga => {
                Some(ToaplanTxTilemap::new(TxGfxMode::StaticRom, 0x1D4, 0, 0x16B, 0, false))
            }
            BoardKind::BgareggaBootleg => {
                Some(ToaplanTxTilemap::new(TxGfxMode::StaticRom, 4, 0, 4, 0, true))
            }
            BoardKind::Batrider | BoardKind::Bbakraid => {
                Some(ToaplanTxTilemap::new(TxGfxMode::BatriderRam, 0x1D4, 0, 0x16B, 0, false))
            }
            BoardKind::Truxton2 => {
                Some(ToaplanTxTilemap::new(TxGfxMode::Truxton2Ram, 0x1D5, 0, 0x16A, 0, false))
            }
            BoardKind::Snowbro2 | BoardKind::Enmadaio => None,
        };

        let oki1_pin7_high = matches!(
            profile.kind,
            BoardKind::Sstriker
                | BoardKind::Kingdmgp
                | BoardKind::Bgaregga
                | BoardKind::BgareggaBootleg
                | BoardKind::Batrider
        );

        let oki1_gal = matches!(
            profile.kind,
            BoardKind::Bgaregga | BoardKind::BgareggaBootleg | BoardKind::Batrider
        )
        .then(|| RaizingOkiBanker::new(&oki1_rom));
        let oki2_gal =
            (profile.kind == BoardKind::Batrider).then(|| RaizingOkiBanker::new(&oki2_rom));

        let shared_ram_len = match profile.kind {
            BoardKind::Bbakraid => 0x4000,
            BoardKind::Sstriker
            | BoardKind::Kingdmgp
            | BoardKind::Bgaregga
            | BoardKind::BgareggaBootleg
            | BoardKind::Batrider => 0x2000,
            _ => 0,
        };

        let mut eeprom = Eeprom93c66::new();
        if let Some(default_eep) = rom_set.region("eeprom") {
            eeprom.load(default_eep);
        }

        let state = RaizingState {
            profile,
            main_rom,
            audio_rom,
            gp9001_gfx,
            text_rom,
            oki1_rom,
            oki2_rom,
            ymz_rom,
            main_ram: vec![0; 0x10000],
            shared_ram: vec![0; shared_ram_len],
            unused_pal_ram: vec![0; 0x400],
            tx_extra_ram: vec![0; 0x700],
            vdp,
            tx,
            palette_ram: vec![0; 0x800],
            pen_buf: vec![0; SCREEN_WIDTH * SCREEN_HEIGHT],
            pri_buf: vec![0; SCREEN_WIDTH * SCREEN_HEIGHT],
            z80_bank: 0,
            z80_busreq: false,
            z80_cycle_bias: 0,
            z80_reset_pending: false,
            z80_nmi_line: false,
            z80_nmi_edge: false,
            soundlatch: [0; 4],
            soundlatch0_pending: false,
            snd_irq_to_68k: false,
            bbakraid_next_z80_irq: BBAKRAID_Z80_IRQ_PERIOD,
            bbakraid_z80_irq_pending: false,
            ym2151: Ym2151::new(),
            oki1: Oki6295::new(oki1_pin7_high),
            oki2: Oki6295::new(false),
            ymz280b: Ymz280b::new(),
            oki1_gal,
            oki2_gal,
            oki1_simple_bank: 0,
            eeprom,
            master_cycle: 0,
            line_start_master: 0,
            current_scanline: 0,
            ym_master_cycle: 0,
            ym_sample_rem: 0,
            oki1_master_cycle: 0,
            oki1_sample_rem: 0,
            oki2_master_cycle: 0,
            oki2_sample_rem: 0,
            ymz_master_cycle: 0,
            ymz_sample_rem: 0,
            render_audio_now: false,
            ym_buf: Vec::with_capacity(2048),
            oki1_buf: Vec::with_capacity(1024),
            oki2_buf: Vec::with_capacity(1024),
            ymz_buf: Vec::with_capacity(2048),
            input: FrameInput::default(),
            driver_cfg: *config,
            enmadaio_dial: 0,
        };

        let mut board = Self {
            desc: rom_set.desc,
            m68k: M68kCpu::new(),
            z80: crate::z80::power_on(),
            state,
            fb: Framebuffer::new(SCREEN_WIDTH as u32, SCREEN_HEIGHT as u32),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            audio_sample_rem: 0,
            frame_count: 0,
        };
        board.reset();
        Ok(board)
    }

    fn target_m68k_cycles(&self, master_cycle: u64) -> u64 {
        let hz = self.state.m68k_clock_hz();
        ((u128::from(master_cycle) * u128::from(hz)) / u128::from(MASTER_CLOCK_HZ)) as u64
    }

    fn z80_clock_ratio(&self) -> (u64, u64) {
        match self.state.kind() {
            BoardKind::Batrider | BoardKind::Bbakraid => (16, 81), // (32/6) / 27 = 16 / 81
            _ => (4, 27),                                          // 4 MHz / 27 MHz
        }
    }

    fn target_z80_cycles(&self, master_cycle: u64) -> u64 {
        let (num, den) = self.z80_clock_ratio();
        ((u128::from(master_cycle) * u128::from(num)) / u128::from(den)) as u64
    }
}

impl ArcadeDriver for RaizingBoard {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        match self.state.kind() {
            BoardKind::Sstriker => {
                "Raizing GP9001 (68000 16MHz + Z80 4MHz + YM2151 + OKI6295 + TxTilemap)".into()
            }
            BoardKind::Kingdmgp => {
                "Raizing GP9001 (68000 16MHz + Z80 4MHz + YM2151 + Banked OKI6295 + TxTilemap)"
                    .into()
            }
            BoardKind::Bgaregga | BoardKind::BgareggaBootleg => {
                "Raizing GP9001 (68000 16MHz + Z80 4MHz + YM2151 + GAL-Banked OKI6295 + TxTilemap)"
                    .into()
            }
            BoardKind::Batrider => {
                "Raizing GP9001 (68000 16MHz + Z80 5.33MHz + YM2151 + 2x OKI6295 + DMA TxTilemap)"
                    .into()
            }
            BoardKind::Bbakraid => {
                "Eighting GP9001 (68000 16MHz + Z80 5.33MHz + YMZ280B + 93C66 EEPROM + DMA TxTilemap)"
                    .into()
            }
            BoardKind::Snowbro2 => {
                "Toaplan 2 GP9001 (68000 16MHz + YM2151 + Banked OKI6295)".into()
            }
            BoardKind::Truxton2 => {
                "Toaplan 2 GP9001 (68000 16MHz + YM2151 + OKI6295 + 64KB TxTilemap)".into()
            }
            BoardKind::Enmadaio => {
                "Toaplan 2 GP9001 (68000 10MHz + YM2151 + 96-Bank OKI6295)".into()
            }
        }
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.state.input = *input;
        self.state.render_audio_now = render_audio;
        self.state.ym_buf.clear();
        self.state.oki1_buf.clear();
        self.state.oki2_buf.clear();
        self.state.ymz_buf.clear();

        if self.state.kind() == BoardKind::Enmadaio {
            if input.pads[0].has(ArcadePad::LEFT) {
                self.state.enmadaio_dial = self.state.enmadaio_dial.wrapping_sub(4);
            } else if input.pads[0].has(ArcadePad::RIGHT) {
                self.state.enmadaio_dial = self.state.enmadaio_dial.wrapping_add(4);
            }
        }

        let has_z80 = self.state.has_z80();
        let m68k_clock_hz = self.state.m68k_clock_hz();
        let (z80_num, z80_den) = self.z80_clock_ratio();

        // The frame starts at VBLANK. Each VBLANK but the one at power on (`crate::frame`) shifts
        // the sprite buffer and sets the VINT for line 0xE6 (MAME `gp9001.cpp` `screen_eof`).
        let first = self.state.master_cycle == 0;
        for i in 0..TOTAL_VTOTAL {
            let line = (VBLANK_LINE + i) % TOTAL_VTOTAL;
            self.state.current_scanline = line;
            self.state.line_start_master = self.state.master_cycle;

            if line == VBLANK_LINE && !first {
                self.state.vdp.screen_eof();
            }

            if line == VINT_LINE && !first {
                self.state.vdp.raise_vint();
                self.m68k.invalidate_irq_cache();
            }

            let next_master = self.state.master_cycle + MASTER_CYCLES_PER_LINE;
            // The next line's events fall just below its first cycle (`crate::frame`).
            let m68k_until = self.target_m68k_cycles(next_master) - 1;
            if self.m68k.cycles() < m68k_until {
                let mut bus = M68kBusView { st: &mut self.state, m68k_clock_hz };
                self.m68k.run(&mut bus, m68k_until);
            }

            if has_z80 {
                if self.state.z80_reset_pending {
                    self.state.z80_reset_pending = false;
                    self.z80.reset();
                    let cur_z80 = self.z80.cycles();
                    self.state.bbakraid_next_z80_irq = cur_z80 + BBAKRAID_Z80_IRQ_PERIOD;
                    self.state.bbakraid_z80_irq_pending = false;
                }
                let wall_z80 = self.target_z80_cycles(next_master);
                let z80_until = wall_z80.saturating_sub(self.state.z80_cycle_bias);
                if self.state.z80_busreq {
                    self.state.z80_cycle_bias += z80_until.saturating_sub(self.z80.cycles());
                } else if self.z80.cycles() < z80_until {
                    let prev_snd_irq = self.state.snd_irq_to_68k;
                    let mut zbus = Z80BusView { st: &mut self.state, z80_num, z80_den };
                    self.z80.run(&mut zbus, z80_until);
                    if !prev_snd_irq && self.state.snd_irq_to_68k {
                        self.m68k.invalidate_irq_cache();
                    }
                }
            }

            self.state.master_cycle = next_master;
        }
        if render_video {
            self.state.render_rgba(&mut self.fb);
        }

        // Catch all sound chips up to the exact frame boundary.
        let end_master = self.state.master_cycle;
        self.state.catch_up_ym2151(end_master);
        self.state.catch_up_oki1(end_master);
        self.state.catch_up_oki2(end_master);
        self.state.catch_up_ymz280b(end_master);

        // Compute exact 44.1 kHz stereo output sample count for this 59.6374 Hz frame.
        self.audio_sample_rem += u64::from(DEFAULT_SAMPLE_RATE) * MASTER_CYCLES_PER_FRAME;
        let out_frames = (self.audio_sample_rem / MASTER_CLOCK_HZ) as usize;
        self.audio_sample_rem %= MASTER_CLOCK_HZ;

        self.mixer.begin_frame(out_frames);
        if render_audio {
            let st = &self.state;
            match st.kind() {
                BoardKind::Sstriker | BoardKind::Kingdmgp => {
                    self.mixer.mix_resampled_sum(&st.ym_buf, route(0.35, YM2151));
                    self.mixer.mix_resampled_mono(&st.oki1_buf, route(0.50, MSM6295));
                }
                BoardKind::Bgaregga | BoardKind::BgareggaBootleg => {
                    self.mixer.mix_resampled_sum(&st.ym_buf, route(0.30, YM2151));
                    self.mixer.mix_resampled_mono(&st.oki1_buf, route(0.60, MSM6295));
                }
                BoardKind::Batrider => {
                    self.mixer.mix_resampled_sum(&st.ym_buf, route(0.25, YM2151));
                    self.mixer.mix_resampled_mono(&st.oki1_buf, route(0.50, MSM6295));
                    self.mixer.mix_resampled_mono(&st.oki2_buf, route(0.50, MSM6295));
                }
                BoardKind::Bbakraid => {
                    self.mixer.mix_resampled_mono(&st.ymz_buf, 256);
                }
                BoardKind::Snowbro2 | BoardKind::Truxton2 | BoardKind::Enmadaio => {
                    if st.kind() == BoardKind::Truxton2 {
                        self.mixer.mix_resampled_stereo(&st.ym_buf, route(0.50, YM2151));
                    } else {
                        self.mixer.mix_resampled_sum(&st.ym_buf, route(0.50, YM2151));
                    }
                    self.mixer.mix_resampled_mono(&st.oki1_buf, route(0.50, MSM6295));
                }
            }
        }
        self.mixer.finish_frame(false);
        self.frame_count += 1;
    }

    fn reset(&mut self) {
        self.state.reset();
        let m68k_clock_hz = self.state.m68k_clock_hz();
        {
            let mut bus = M68kBusView { st: &mut self.state, m68k_clock_hz };
            self.m68k.reset(&mut bus);
        }
        self.z80 = crate::z80::power_on();
        self.fb.clear([0, 0, 0, 0xFF]);
        self.mixer.reset();
        self.audio_sample_rem = 0;
        self.frame_count = 0;
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: self.fb.width(), height: self.fb.height(), rgba: self.fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.state.driver_cfg = *config;
    }

    fn fast_boot_frames(&self) -> usize {
        match self.state.kind() {
            BoardKind::Bgaregga | BoardKind::BgareggaBootleg => 2900,
            BoardKind::Batrider | BoardKind::Bbakraid => 1250,
            BoardKind::Truxton2 => 360,
            _ => 180,
        }
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"RAIZ", 1, |io, _| {
            self.m68k.state(io);
            self.z80.state(io);
            io.bytes(&mut self.state.main_ram);
            io.bytes(&mut self.state.shared_ram);
            state_u16_slice(io, &mut self.state.unused_pal_ram);
            state_u16_slice(io, &mut self.state.tx_extra_ram);
            self.state.vdp.state(io);
            if let Some(ref mut tx) = self.state.tx {
                tx.state(io);
            }
            state_u16_slice(io, &mut self.state.palette_ram);

            self.state.z80_bank.state(io);
            self.state.z80_busreq.state(io);
            self.state.z80_cycle_bias.state(io);
            self.state.z80_reset_pending.state(io);
            self.state.z80_nmi_line.state(io);
            self.state.z80_nmi_edge.state(io);
            self.state.soundlatch.state(io);
            self.state.soundlatch0_pending.state(io);
            self.state.snd_irq_to_68k.state(io);
            self.state.bbakraid_next_z80_irq.state(io);
            self.state.bbakraid_z80_irq_pending.state(io);

            self.state.ym2151.state(io);
            self.state.oki1.state(io);
            self.state.oki2.state(io);
            self.state.ymz280b.state(io);
            if let Some(ref mut gal) = self.state.oki1_gal {
                gal.slots.state(io);
                if io.loading() {
                    gal.rebuild_all(&self.state.oki1_rom);
                }
            }
            if let Some(ref mut gal) = self.state.oki2_gal {
                gal.slots.state(io);
                if io.loading() {
                    gal.rebuild_all(&self.state.oki2_rom);
                }
            }
            self.state.oki1_simple_bank.state(io);
            self.state.eeprom.state(io);

            self.state.master_cycle.state(io);
            self.state.line_start_master.state(io);
            self.state.current_scanline.state(io);
            self.state.ym_master_cycle.state(io);
            self.state.ym_sample_rem.state(io);
            self.state.oki1_master_cycle.state(io);
            self.state.oki1_sample_rem.state(io);
            self.state.oki2_master_cycle.state(io);
            self.state.oki2_sample_rem.state(io);
            self.state.ymz_master_cycle.state(io);
            self.state.ymz_sample_rem.state(io);
            self.state.enmadaio_dial.state(io);

            self.mixer.state(io);
            self.audio_sample_rem.state(io);
            self.frame_count.state(io);
        });
    }

    fn nvram(&self) -> Option<&[u8]> {
        if self.state.kind() == BoardKind::Bbakraid { Some(self.state.eeprom.data()) } else { None }
    }

    fn load_nvram(&mut self, data: &[u8]) {
        if self.state.kind() == BoardKind::Bbakraid {
            self.state.eeprom.load(data);
        }
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.state.main_ram)
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use cab_rom::{EmptyRomSource, build_stored_zip, load_rom_set};
    use forge_state::{StateIo, Stateful};

    use super::*;

    #[test]
    fn raizing_manifests_are_unique_and_complete() {
        let drvs = drivers();
        assert_eq!(drvs.len(), 5);
        let drv_ids: HashSet<&str> = drvs.iter().map(|d| d.driver_id).collect();
        assert_eq!(drv_ids.len(), 5);

        let sets = rom_sets();
        assert_eq!(sets.len(), 34);

        let mut seen = HashSet::new();
        let mut parents = 0usize;
        let mut clones = 0usize;
        for s in &sets {
            assert!(seen.insert(s.shortname), "duplicate shortname '{}'", s.shortname);
            assert!(
                drv_ids.contains(s.driver_id),
                "unknown driver_id '{}' on '{}'",
                s.driver_id,
                s.shortname
            );
            if s.parent.is_some() {
                clones += 1;
            } else {
                parents += 1;
            }
        }
        assert_eq!(parents, 8);
        assert_eq!(clones, 26);

        for s in &sets {
            if let Some(p) = s.parent {
                assert!(seen.contains(p), "clone '{}' missing parent '{}'", s.shortname, p);
            }
        }
    }

    #[test]
    fn gp9001_and_txtilemap_savestate_roundtrip() {
        let mut vdp = Gp9001::new(true, true);
        vdp.write(0x00, 0x0010, 0xFFFF);
        vdp.write(0x04, 0x1234, 0xFFFF);
        vdp.write(0x08, 0x0080, 0xFFFF);
        vdp.write(0x0C, 0x0055, 0xFFFF);
        vdp.set_object_bank(3, 0x0A);
        vdp.raise_vint();

        let mut tx = ToaplanTxTilemap::new(TxGfxMode::BatriderRam, 0x1D4, 0, 0x16B, 0, false);
        tx.write_videoram(7, 0x2468, 0xFFFF);
        tx.write_lineselect(12, 0x800C, 0xFFFF);
        tx.write_linescroll(12, 0x0033, 0xFFFF);
        tx.write_gfxram(42, 0xCAFE, 0xFFFF);

        let mut saver = StateIo::save();
        vdp.state(&mut saver);
        tx.state(&mut saver);
        let blob = saver.into_bytes();

        let mut vdp2 = Gp9001::new(true, true);
        let mut tx2 = ToaplanTxTilemap::new(TxGfxMode::BatriderRam, 0x1D4, 0, 0x16B, 0, false);
        let mut loader = StateIo::load(blob);
        vdp2.state(&mut loader);
        tx2.state(&mut loader);
        assert!(loader.failed().is_none());

        assert_eq!(vdp2.tm_vram[0][0x10], 0x1234);
        assert_eq!(vdp2.tm_scrollx[0], 0x0055);
        assert!(vdp2.tm_flipx[0]);
        assert_eq!(vdp2.gfxrom_bank[3], 0x0A);
        assert!(vdp2.vint_irq);

        assert_eq!(tx2.read_videoram(7), 0x2468);
        assert_eq!(tx2.read_lineselect(12), 0x800C);
        assert_eq!(tx2.read_linescroll(12), 0x0033);
        assert_eq!(tx2.read_gfxram(42), 0xCAFE);
    }

    #[test]
    fn synthetic_board_savestate_roundtrip_is_deterministic() {
        use cab_rom::{Orientation, RomEntry, RomFlags, RomRegionDesc, ScreenSpec};

        // Minimal valid 68000 vector table + tight BRA.S -2 loop at 0x0100.
        let mut main_rom = vec![0u8; 0x200];
        main_rom[0..4].copy_from_slice(&0x0010_8000u32.to_be_bytes()); // SSP
        main_rom[4..8].copy_from_slice(&0x0000_0100u32.to_be_bytes()); // PC
        main_rom[0x100..0x102].copy_from_slice(&0x60FEu16.to_be_bytes()); // BRA.S $100

        let gp_rom = vec![0xAAu8; 0x100];
        let oki_rom = vec![0x00u8; 0x400];

        let zip = build_stored_zip(&[
            ("main.bin", &main_rom),
            ("gp.bin", &gp_rom),
            ("oki.bin", &oki_rom),
        ]);

        static MAIN_E: &[RomEntry] = &[RomEntry {
            name: "main.bin",
            size: 0x200,
            crc32: 0,
            offset: 0,
            flags: RomFlags::NONE,
        }];
        static GP_E: &[RomEntry] =
            &[RomEntry { name: "gp.bin", size: 0x100, crc32: 0, offset: 0, flags: RomFlags::NONE }];
        static OKI_E: &[RomEntry] = &[RomEntry {
            name: "oki.bin",
            size: 0x400,
            crc32: 0,
            offset: 0,
            flags: RomFlags::NONE,
        }];
        static REGS: &[RomRegionDesc] = &[
            RomRegionDesc { name: "maincpu", total_size: 0x80000, fill_byte: 0, entries: MAIN_E },
            RomRegionDesc { name: "gp9001", total_size: 0x100, fill_byte: 0, entries: GP_E },
            RomRegionDesc { name: "oki", total_size: 0x400, fill_byte: 0, entries: OKI_E },
        ];
        static DESC: RomSetDesc = RomSetDesc {
            shortname: "snowbro2",
            parent: None,
            bios: None,
            description: "Synthetic Snow Bros. 2 Test",
            year: "1994",
            manufacturer: "Test",
            driver_id: DRIVER_SNOWBRO2,
            screen: ScreenSpec {
                width: 320,
                height: 240,
                refresh_hz: manifests::GP9001_REFRESH_HZ,
                orientation: Orientation::Horizontal,
            },
            players: 4,
            buttons: 2,
            uses_pointer: false,
            uses_analog: false,
            regions: REGS,
        };

        let loaded = load_rom_set(&DESC, &zip, &EmptyRomSource).expect("synthetic load");
        let cfg = DriverConfig::default();
        let mut board_a = RaizingBoard::new(&loaded, &cfg).expect("board_a");
        let mut board_b = RaizingBoard::new(&loaded, &cfg).expect("board_b");

        let input = FrameInput::default();
        for _ in 0..5 {
            board_a.step_frame(&input, true, true);
        }

        let mut saver = StateIo::save();
        board_a.state(&mut saver);
        let snap = saver.into_bytes();

        let mut loader = StateIo::load(snap);
        board_b.state(&mut loader);
        assert!(loader.failed().is_none());

        for _ in 0..5 {
            board_a.step_frame(&input, true, true);
            board_b.step_frame(&input, true, true);
        }
        assert_eq!(board_a.video_frame().rgba, board_b.video_frame().rgba);
        assert_eq!(board_a.audio_samples(), board_b.audio_samples());
    }
}
