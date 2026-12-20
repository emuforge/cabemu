//! Data East's Battle Rangers board: a HuC6280 with the PC Engine's HuC6270 and HuC6260 for the
//! picture, and a second HuC6280 that drives a YM2203, an MSM5205 and its own PSG.
//!
//! A port of MAME 0.289's `src/mame/dataeast/battlera.cpp` (BSD-3-Clause, Bryan McPhail).

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::levels::{MSM5205, route};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_huc6270::vce::{MASTER_PER_SCANLINE, Vce};
use forge_huc6270::vdc::{Vdc, VdcPixel, cr};
use forge_huc6280::{Bus, Huc6280, Psg, irq, vector};
use forge_msm5205::Msm5205;
use forge_state::{StateIo, Stateful};
use forge_ym2203::Ym2203;

use super::kit::{Clocked, low_bits};
use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput, VideoFrame};

/// The driver's name.
pub const DRIVER_ID: &str = "battlera";

/// The master clock in Hz: the CPUs take three of its cycles each.
const MASTER: u64 = 21_477_272;
/// Lines a frame.
const LINES: u16 = 263;
const SIZE: (usize, usize) = (256, 242);
/// The MSM5205 takes a nibble every 48 cycles of its 384 kHz clock: master cycles times 384,000
/// a nibble.
const NIBBLE: u64 = MASTER * 48;
const MSM_HZ: u64 = 384_000;
/// `forge-huc6280`'s PSG, as MAME's level of Battle Rangers' music measures it.
const PSG: f64 = 1.5;

/// The main HuC6280's bus.
struct Main {
    rom: Vec<u8>,
    ram: Box<[u8; 0x2000]>,
    vdc: Vdc,
    vce: Vce,
    /// Which of the five input ports a read of the CPU's port takes: a low bit each.
    select: u8,
    /// Player 1, player 2, coins, then the two banks of switches.
    ports: [u8; 5],
    /// A command for the sound CPU, not yet passed on.
    command: Option<u8>,
}

impl Bus for Main {
    #[inline(always)]
    fn read(&mut self, phys: u32) -> u8 {
        match phys {
            0..=0xF_FFFF => self.rom[phys as usize % self.rom.len()],
            0x1E_1000..=0x1E_13FF => {
                let word = self.vce.cram[(phys as usize & 0x3FF) >> 1];
                (word >> ((phys & 1) * 8)) as u8
            }
            0x1F_0000..=0x1F_1FFF => self.ram[phys as usize & 0x1FFF],
            0x1F_E000..=0x1F_E3FF => self.vdc.read(phys as u8),
            0x1F_E400..=0x1F_E7FF => self.vce.read(phys as u16),
            0x1F_F000..=0x1F_F3FF => {
                let mut v = 0xFF;
                for (n, &port) in self.ports.iter().enumerate() {
                    if self.select >> n & 1 == 0 {
                        v &= port;
                    }
                }
                v
            }
            _ => 0,
        }
    }

    #[inline(always)]
    fn write(&mut self, phys: u32, val: u8) {
        match phys {
            0x1E_0800 => self.command = Some(val),
            0x1E_1000..=0x1E_13FF => {
                // The board writes the colour table directly, a byte at a time.
                let n = (phys as usize & 0x3FF) >> 1;
                let shift = (phys & 1) * 8;
                let word = (self.vce.cram[n] & !(0xFF << shift)) | (u16::from(val) << shift);
                self.vce.cram[n] = word & 0x1FF;
                self.vce.rgba_lut[n] = Vce::grb333_to_rgba(word & 0x1FF, self.vce.grayscale());
            }
            0x1F_0000..=0x1F_1FFF => self.ram[phys as usize & 0x1FFF] = val,
            0x1F_E000..=0x1F_E3FF => self.vdc.write(phys as u8, val),
            0x1F_E400..=0x1F_E7FF => self.vce.write(phys as u16, val),
            0x1F_F000..=0x1F_F3FF => self.select = val,
            _ => {}
        }
    }

    #[inline(always)]
    fn irq_lines(&self) -> u8 {
        if self.vdc.irq_pending { irq::IRQ1 } else { 0 }
    }

    #[inline(always)]
    fn program_ahead(&self, phys: u32) -> Option<&[u8; 4]> {
        let at = phys as usize;
        if phys < 0x10_0000 && at + 4 <= self.rom.len() {
            self.rom[at..at + 4].try_into().ok()
        } else if (0x1F_0000..0x1F_1FFD).contains(&phys) {
            self.ram[at & 0x1FFF..(at & 0x1FFF) + 4].try_into().ok()
        } else {
            None
        }
    }

    #[inline(always)]
    fn read_is_pure(&self, phys: u32) -> bool {
        phys < 0x10_0000 || (0x1F_0000..0x1F_2000).contains(&phys)
    }
}

/// The sound HuC6280's bus.
struct Sound {
    rom: Vec<u8>,
    ram: Box<[u8; 0x2000]>,
    psg: Psg,
    opn: Clocked<Ym2203>,
    msm: Msm5205,
    /// The byte whose high nibble the MSM5205 takes next.
    next: u8,
    /// Every second nibble interrupts the CPU, and holds its line until it is taken.
    odd: bool,
    held: bool,
    command: u8,
    waiting: bool,
    /// Master cycles since power on.
    now: u64,
}

impl Bus for Sound {
    #[inline(always)]
    fn read(&mut self, phys: u32) -> u8 {
        match phys {
            0..=0xFFFF => self.rom[phys as usize % self.rom.len()],
            0x1F_0000..=0x1F_1FFF => self.ram[phys as usize & 0x1FFF],
            0x1F_F000..=0x1F_F3FF => {
                self.waiting = false;
                self.command
            }
            _ => 0,
        }
    }

    #[inline(always)]
    fn write(&mut self, phys: u32, val: u8) {
        match phys {
            0x04_0000..=0x04_0001 => self.opn.write(phys as u8 & 1, val, self.now),
            0x08_0000..=0x08_0001 => self.next = val,
            0x1F_0000..=0x1F_1FFF => self.ram[phys as usize & 0x1FFF] = val,
            0x1F_E800..=0x1F_EBFF => {
                self.psg.write(phys as u16 & 0x0F, val);
            }
            // The port's output lets the MSM5205 out of reset.
            0x1F_F000..=0x1F_F3FF => self.msm.set_reset(false),
            _ => {}
        }
    }

    #[inline(always)]
    fn irq_lines(&self) -> u8 {
        (if self.waiting { irq::IRQ1 } else { 0 }) | if self.held { irq::IRQ2 } else { 0 }
    }

    #[inline(always)]
    fn acknowledge(&mut self, taken: u16) {
        if taken == vector::IRQ2 {
            self.held = false;
        }
    }

    #[inline(always)]
    fn program_ahead(&self, phys: u32) -> Option<&[u8; 4]> {
        let at = phys as usize;
        if at + 4 <= self.rom.len() { self.rom[at..at + 4].try_into().ok() } else { None }
    }

    #[inline(always)]
    fn read_is_pure(&self, phys: u32) -> bool {
        phys < 0x1_0000 || (0x1F_0000..0x1F_2000).contains(&phys)
    }

    #[inline(always)]
    fn advance_master(&mut self, delta: u32) {
        self.now += u64::from(delta);
    }
}

/// The board.
struct BattleDriver {
    desc: &'static RomSetDesc,
    cpu: Huc6280,
    main: Main,
    audio: Huc6280,
    sound: Sound,
    /// Master cycles that each CPU ran past its last line.
    debts: (u32, u32),
    /// How far into the MSM5205's next nibble, in master cycles times 384,000.
    phase: u64,
    adpcm: Vec<i16>,
    line: Vec<VdcPixel>,
    out_frac: u64,
    fb: Framebuffer,
    mixer: AudioMixer,
}

impl BattleDriver {
    /// Runs the sound CPU for `cycles` master cycles, with the MSM5205's nibbles at their times.
    fn run_sound(&mut self, mut cycles: u32) {
        while cycles > 0 {
            let to_nibble = (NIBBLE - self.phase).div_ceil(MSM_HZ);
            let step = cycles.min(to_nibble as u32);
            self.run_audio_cpu(step);
            cycles -= step;
            self.phase += u64::from(step) * MSM_HZ;
            if self.phase >= NIBBLE {
                self.phase -= NIBBLE;
                let s = &mut self.sound;
                s.msm.write_data(s.next >> 4);
                s.next <<= 4;
                self.adpcm.push(s.msm.step_vck());
                s.odd = !s.odd;
                if s.odd {
                    s.held = true;
                }
            }
        }
    }

    fn run_audio_cpu(&mut self, cycles: u32) {
        let debt = &mut self.debts.1;
        if *debt >= cycles {
            *debt -= cycles;
            return;
        }
        let budget = cycles - *debt;
        let spent = self.audio.run_budget(&mut self.sound, budget);
        self.sound.psg.tick(spent, false);
        *debt = spent - budget;
    }
}

impl ArcadeDriver for BattleDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "Data East (HuC6280 @ 7.16 MHz + HuC6270 + HuC6260; HuC6280 + YM2203 + MSM5205)".to_string()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, _render_audio: bool) {
        const KEYS: [(u16, u16); 8] = [
            (ArcadePad::UP, 0x01),
            (ArcadePad::DOWN, 0x02),
            (ArcadePad::LEFT, 0x04),
            (ArcadePad::RIGHT, 0x08),
            (ArcadePad::BTN1, 0x10),
            (ArcadePad::BTN2, 0x20),
            (ArcadePad::BTN3, 0x40),
            (ArcadePad::START, 0x80),
        ];
        let [p1, p2] = [input.pads[0], input.pads[1]];
        let m = &mut self.main;
        m.ports[0] = low_bits(p1, &KEYS) as u8;
        m.ports[1] = low_bits(p2, &KEYS) as u8;
        m.ports[2] =
            (low_bits(p1, &[(ArcadePad::COIN, 1)]) & low_bits(p2, &[(ArcadePad::COIN, 2)])) as u8;

        self.sound.psg.clear_buffer();
        self.adpcm.clear();
        self.main.vdc.start_frame();
        for scanline in 0..LINES {
            let budget = MASTER_PER_SCANLINE;
            if self.debts.0 >= budget {
                self.debts.0 -= budget;
            } else {
                let want = budget - self.debts.0;
                let spent = self.cpu.run_budget(&mut self.main, want);
                self.debts.0 = spent - want;
            }
            if let Some(command) = self.main.command.take() {
                self.sound.command = command;
                self.sound.waiting = true;
            }
            self.run_sound(budget);

            let m = &mut self.main;
            let wide = m.vdc.display_width().clamp(256, 512);
            // MAME's screen begins two lines before the first that the VDC shows.
            if let Some(y) = m.vdc.step_scanline(scanline, LINES, &mut self.line, wide)
                && render_video
                && let Some(y) = y.checked_sub(2)
                && y < SIZE.1
            {
                let lut = &m.vce.rgba_lut;
                let on = m.vdc.regs[0x05] & (cr::BB | cr::SB) != 0;
                let backdrop = if on { lut[0] } else { lut[256] };
                let row = &mut self.fb.rgba_mut().as_chunks_mut::<4>().0[y * SIZE.0..][..SIZE.0];
                for (to, px) in row.iter_mut().zip(&self.line) {
                    *to = if px.opaque { lut[usize::from(px.index) & 0x1FF] } else { backdrop };
                }
            }
        }

        let frame = u64::from(LINES) * u64::from(MASTER_PER_SCANLINE);
        self.out_frac += u64::from(DEFAULT_SAMPLE_RATE) * frame;
        let out = (self.out_frac / MASTER) as usize;
        self.out_frac %= MASTER;
        self.mixer.begin_frame(out);
        let s = &mut self.sound;
        s.opn.mix(&mut self.mixer, s.now);
        // The PSG's two sides to one speaker at 0.6.
        self.mixer.mix_resampled_sum(&s.psg.buffer, route(0.6, PSG));
        self.mixer.mix_resampled_mono(&self.adpcm, route(0.85, MSM5205));
        let _ = self.mixer.finish_frame(false);
    }

    fn reset(&mut self) {
        let m = &mut self.main;
        m.ram.fill(0);
        m.vdc.reset();
        m.vce.reset();
        (m.select, m.command) = (0xFF, None);
        self.cpu = Huc6280::new();
        self.cpu.reset(&mut self.main);
        let s = &mut self.sound;
        s.ram.fill(0);
        s.psg.reset();
        s.msm = Msm5205::new();
        s.msm.set_prescaler_code(0);
        (s.next, s.odd, s.held, s.command, s.waiting) = (0, false, false, 0, false);
        s.opn.reset(s.now);
        self.audio = Huc6280::new();
        self.audio.reset(&mut self.sound);
        self.debts = (0, 0);
        self.phase = 0;
        self.mixer.reset();
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: SIZE.0 as u32, height: SIZE.1 as u32, rgba: self.fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.cpu.set_overclock_percent(config.cpu_speed_percent);
        let m = &mut self.main;
        // Switches: three lives, normal difficulty, continues, demo sounds.
        m.ports[3] = 0xFF;
        m.ports[4] = 0xFF;
        if config.free_play {
            m.ports[4] &= !0x0F;
        }
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"BTRA", 1, |io, _| {
            self.cpu.state(io);
            let m = &mut self.main;
            io.bytes(&mut m.ram[..]);
            m.vdc.state(io);
            m.vce.state(io);
            m.select.state(io);
            self.audio.state(io);
            let s = &mut self.sound;
            io.bytes(&mut s.ram[..]);
            s.psg.state(io);
            s.opn.state(io);
            s.msm.state(io);
            s.next.state(io);
            s.odd.state(io);
            s.held.state(io);
            s.command.state(io);
            s.waiting.state(io);
            s.now.state(io);
            self.debts.0.state(io);
            self.debts.1.state(io);
            self.phase.state(io);
            self.out_frac.state(io);
        });
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.main.ram[..])
    }
}

/// Creates the board of `rom_set`.
///
/// # Errors
/// When a ROM region is missing.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    let region = |name: &str| rom_set.require_region(name);
    let mut psg = Psg::with_clock(MASTER as f64 / 6.0, DEFAULT_SAMPLE_RATE);
    psg.reset();
    let mut driver = BattleDriver {
        desc: rom_set.desc,
        cpu: Huc6280::new(),
        main: Main {
            rom: region("maincpu")?.to_vec(),
            ram: Box::new([0; 0x2000]),
            vdc: Vdc::with_vram(0x1_0000),
            vce: Vce::new(),
            select: 0xFF,
            ports: [0xFF; 5],
            command: None,
        },
        audio: Huc6280::new(),
        sound: Sound {
            rom: region("audiocpu")?.to_vec(),
            ram: Box::new([0; 0x2000]),
            psg,
            // At 0.4 of full scale.
            opn: Clocked::new(Ym2203::new(), 1_500_000, 72, MASTER, 102),
            msm: Msm5205::new(),
            next: 0,
            odd: false,
            held: false,
            command: 0,
            waiting: false,
            now: 0,
        },
        debts: (0, 0),
        phase: 0,
        adpcm: Vec::new(),
        line: vec![VdcPixel::default(); 512],
        out_frac: 0,
        fb: Framebuffer::new(SIZE.0 as u32, SIZE.1 as u32),
        mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
    };
    driver.apply_config(config);
    driver.reset();
    Ok(Box::new(driver))
}
