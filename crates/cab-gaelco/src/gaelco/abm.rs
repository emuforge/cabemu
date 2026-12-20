//! ABM's 68000 boards of 1994 to 1996 (Blomby Car, Water Balls): World Rally's pictures without
//! Gaelco's encryption and microcontroller, with the memory map moved about.
//!
//! A port of MAME 0.289's `src/mame/gaelco/blmbycar.cpp` (BSD-3-Clause, Luca Elia).

use cab_board::drive::{self, Drive, LowHigh, Shifter};
use cab_board::m68k::{self, Irqs};
use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_m68000::{Bus as M68kBus, Cpu as M68kCpu};
use forge_state::{StateIo, Stateful};

use super::common::{
    BankedOki, Dips, FrameClock, Layout, OKI_GAIN, Tiles, byte_lane, byte_of, merge, rom_words,
};
use super::type1_video::{Mixing, TileFormat, Type1Video, VideoMemory, VideoSpec, xbrg444};
use crate::{ArcadeDriver, ArcadePad, ControlHint, DriverConfig, FrameInput, VideoFrame};

/// The driver's name.
pub const DRIVER_ID: &str = "gaelco_abm";

/// The 68000's clock in Hz.
const CLOCK: u64 = 12_000_000;
/// Both games' switches: demo sounds on, joysticks.
const DIPS: Dips =
    Dips { idle: [0xDF, 0xFF], free: [0, 0x80], difficulty: (0, 0x03, [0x02, 0x03, 0x01, 0x00]) };

/// The board behind the 68000's bus.
struct Board {
    /// Blomby Car, whose cabinet may have a wheel.
    driving: bool,
    rom: Vec<u16>,
    ram: Vec<u16>,
    /// Both layers' tile words, the front one's first.
    vram: Vec<u16>,
    /// Scroll registers, y and x of each layer.
    scroll: [u16; 4],
    palette_ram: Vec<u16>,
    palette: Vec<[u8; 4]>,
    sprites: Vec<u16>,
    /// RAM at `440000` that the pictures do not use.
    extra: Vec<u16>,
    irqs: Irqs,
    oki: BankedOki,
    clock: u64,
    switches: [u8; 2],
    test: bool,
    sticks: u16,
    wheel: u8,
    /// The wheel's position, shifted out a bit at a time.
    adc: u8,
    adc_clock: u8,
    /// A line that changes between two reads; what drives it is not known.
    busy: bool,
}

impl Board {
    #[cold]
    fn read_io(&mut self, addr: u32, at: u64) -> u16 {
        match addr {
            0x70_0000 => {
                let word = u16::from_be_bytes([self.switches[1], self.switches[0]]);
                if self.test { word & !0x80 } else { word }
            }
            0x70_0002 => self.sticks,
            0x70_0004 if self.driving => u16::from(self.wheel) << 8 | 0xFF,
            0x70_0006 if self.driving => 0xFFFF,
            0x70_0008 => {
                self.busy = !self.busy;
                u16::from(self.adc >> 7) << 2 | u16::from(self.busy) << 3
            }
            0x70_000E => {
                self.oki.run_to(at, self.clock);
                u16::from(self.oki.read())
            }
            _ => 0,
        }
    }

    #[cold]
    fn write_io(&mut self, addr: u32, val: u16, mask: u16, at: u64) {
        match addr {
            0x10_C000..=0x10_C006 => merge(&mut self.scroll[(addr as usize & 7) >> 1], val, mask),
            0x70_000C if mask & 0xFF != 0 => {
                self.oki.run_to(at, self.clock);
                self.oki.set_bank(val as u8 & 0x0F);
            }
            0x70_000E if mask & 0xFF != 0 => {
                self.oki.run_to(at, self.clock);
                self.oki.write(val as u8);
            }
            0x70_006A if self.driving => self.adc = self.wheel,
            0x70_007A if self.driving && mask & 0xFF != 0 => {
                if self.adc_clock == 0xFF && val as u8 == 0 {
                    self.adc <<= 1;
                }
                self.adc_clock = val as u8;
            }
            _ => {}
        }
    }

    #[inline(always)]
    fn read(&mut self, addr: u32, at: u64) -> u16 {
        let addr = addr & 0xFF_FFFE;
        let word = addr as usize >> 1;
        match addr >> 16 {
            0x00..=0x0F => self.rom[word & (self.rom.len() - 1)],
            0xFE if addr >= 0xFE_C000 => self.ram[word & 0x1FFF],
            0x10 if (0x10_4000..0x10_8000).contains(&addr) => self.vram[word & 0x1FFF],
            0x20 if addr < 0x20_8000 => self.palette_ram[word & 0x1FFF],
            0x44 if addr < 0x44_2000 => self.extra[word & 0x0FFF],
            _ => self.read_io(addr, at),
        }
    }

    #[inline(always)]
    fn write(&mut self, addr: u32, val: u16, mask: u16, at: u64) {
        let addr = addr & 0xFF_FFFE;
        let word = addr as usize >> 1;
        match addr >> 16 {
            0xFE if addr >= 0xFE_C000 => merge(&mut self.ram[word & 0x1FFF], val, mask),
            0x10 if (0x10_4000..0x10_8000).contains(&addr) => {
                merge(&mut self.vram[word & 0x1FFF], val, mask);
            }
            0x20 if addr < 0x20_8000 => {
                let w = &mut self.palette_ram[word & 0x1FFF];
                merge(w, val, mask);
                self.palette[word & 0x1FFF] = xbrg444(*w);
            }
            0x44 if addr < 0x44_2000 => merge(&mut self.extra[word & 0x0FFF], val, mask),
            0x44 if (0x44_4000..0x44_6000).contains(&addr) => {
                merge(&mut self.sprites[word & 0x0FFF], val, mask);
            }
            _ => self.write_io(addr, val, mask, at),
        }
    }
}

impl M68kBus for Board {
    #[inline(always)]
    fn read_byte(&mut self, addr: u32, at: u64) -> u8 {
        byte_of(self.read(addr, at), addr)
    }

    #[inline(always)]
    fn read_word(&mut self, addr: u32, at: u64) -> u16 {
        self.read(addr, at)
    }

    #[inline(always)]
    fn write_byte(&mut self, addr: u32, val: u8, at: u64) {
        let (val, mask) = byte_lane(addr, val);
        self.write(addr, val, mask, at);
    }

    #[inline(always)]
    fn write_word(&mut self, addr: u32, val: u16, at: u64) {
        self.write(addr, val, 0xFFFF, at);
    }

    fn ipl(&mut self, at: u64) -> u8 {
        self.irqs.ipl(at.saturating_sub(4))
    }

    fn ipl_sampled(&mut self, sample: u64, _at: u64) -> u8 {
        self.irqs.ipl(sample)
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        self.irqs.next(at)
    }

    fn acknowledge_interrupt(&mut self, level: u8, _at: u64) -> Option<u8> {
        self.irqs.clear(level);
        None
    }

    #[inline(always)]
    fn write_may_affect_ipl(&self, _addr: u32) -> bool {
        false
    }

    #[inline(always)]
    fn read_is_pure(&self, addr: u32) -> bool {
        let addr = addr & 0xFF_FFFF;
        addr < 0x10_0000 || (0xFE_C000..0xFF_0000).contains(&addr)
    }
}

/// One of the boards.
struct AbmDriver {
    desc: &'static RomSetDesc,
    cpu: M68kCpu,
    board: Board,
    video: Type1Video,
    size: (usize, usize),
    clock: FrameClock,
    fb: Framebuffer,
    mixer: AudioMixer,
    lever: LowHigh,
}

impl AbmDriver {
    /// Whether the switches say that the cabinet has a wheel and a gear lever.
    fn has_wheel(&self) -> bool {
        self.board.driving && self.board.switches[0] & 0x18 != 0x18
    }

    fn read_controls(&mut self, input: &FrameInput) {
        let held = |on: bool, bits: u16| if on { bits } else { 0 };
        let wheel = self.has_wheel();
        let mut sticks = 0u16;
        for player in 0..2 {
            let pad = input.pads[player];
            let drive = Drive::read(input, player);
            let mut low = held(pad.has(ArcadePad::UP), 0x01) | held(pad.has(ArcadePad::DOWN), 0x02);
            if self.board.driving {
                low |= held(drive.right_on(), 0x04)
                    | held(drive.left_on(), 0x08)
                    | held(drive.gas_on(), 0x20);
                if player == 0 {
                    self.lever.step(drive);
                    self.board.wheel = drive.steer_in(0xFF, 0x00);
                    // Without a wheel the lever's line is the joystick's second button.
                    let lever = if wheel { self.lever.high() } else { pad.has(ArcadePad::BTN2) };
                    low |= held(lever, 0x10);
                }
            } else {
                low |= held(pad.has(ArcadePad::RIGHT), 0x04)
                    | held(pad.has(ArcadePad::LEFT), 0x08)
                    | held(pad.has(ArcadePad::BTN2), 0x10)
                    | held(pad.has(ArcadePad::BTN1), 0x20);
            }
            if wheel && player == 0 {
                low &= !0x0F;
            }
            sticks |= low << (player * 8);
        }
        let [p1, p2] = [input.pads[0], input.pads[1]];
        sticks |= held(p1.has(ArcadePad::COIN), 0x0040)
            | held(p2.has(ArcadePad::COIN), 0x0080)
            | held(p1.has(ArcadePad::START), 0x4000)
            | held(p2.has(ArcadePad::START), 0x8000);
        self.board.sticks = !sticks;
        self.board.test = input.service_active || p1.has(ArcadePad::TEST);
    }
}

impl ArcadeDriver for AbmDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "ABM (MC68000 @ 12 MHz + MSM6295)".to_owned()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, _render_audio: bool) {
        self.read_controls(input);
        // A frame starts at vertical blank, with its interrupt (`cab_board::frame`).
        let (start, end) = self.clock.bounds(self.cpu.cycles());
        if let Some(start) = start {
            self.board.irqs.raise_on(&mut self.cpu, 1, FrameClock::irq_at(start));
        }
        crate::trace::run_m68k(&mut self.cpu, &mut self.board, end, |_| true);

        let b = &mut self.board;
        b.oki.run_to(end, b.clock);
        self.mixer.begin_frame(self.clock.out_samples());
        b.oki.mix(&mut self.mixer, OKI_GAIN);
        let _ = self.mixer.finish_frame(false);

        if render_video {
            let memory = VideoMemory {
                vram: &b.vram,
                vregs: b.scroll,
                sprites: &b.sprites,
                palette: &b.palette,
                blitter: &[],
            };
            self.video.render(&memory, self.fb.rgba_mut());
        }
    }

    fn reset(&mut self) {
        let at = self.cpu.cycles();
        let b = &mut self.board;
        for words in [&mut b.ram, &mut b.vram, &mut b.palette_ram, &mut b.sprites, &mut b.extra] {
            words.fill(0);
        }
        b.palette.fill([0, 0, 0, 0xFF]);
        b.scroll = [0; 4];
        b.irqs = Irqs::default();
        (b.adc, b.adc_clock, b.busy) = (0, 0, false);
        b.oki.reset(at, b.clock);
        self.lever.reset();
        m68k::reset(&mut self.cpu, b);
        self.clock.reset();
        self.mixer.reset();
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        let (w, h) = self.size;
        VideoFrame { width: w as u32, height: h as u32, rgba: self.fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.clock.set_speed(config.cpu_speed_percent);
        self.board.clock = self.clock.now();
        self.board.switches = DIPS.apply(config);
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"GABM", 1, |io, _| {
            self.cpu.state(io);
            let b = &mut self.board;
            for words in [&mut b.ram, &mut b.vram, &mut b.palette_ram, &mut b.sprites, &mut b.extra]
            {
                let size = words.len();
                words.state(io);
                if io.loading() && words.len() != size {
                    words.resize(size, 0);
                    io.fail("an ABM board's RAM has another size");
                    return;
                }
            }
            b.scroll.state(io);
            b.irqs.held.state(io);
            b.irqs.at.state(io);
            b.oki.state(io);
            b.adc.state(io);
            b.adc_clock.state(io);
            b.busy.state(io);
            self.lever.state(io);
            self.clock.state(io);
            if io.loading() {
                for (to, &w) in b.palette.iter_mut().zip(&b.palette_ram) {
                    *to = xbrg444(w);
                }
            }
        });
    }

    fn system_ram_words(&self) -> Option<&[u16]> {
        Some(&self.board.ram)
    }

    fn control_hints(&self) -> Vec<ControlHint> {
        if self.has_wheel() {
            drive::hints(Shifter::LowHigh, false, &[])
        } else if self.board.driving {
            drive::hints(Shifter::None, false, &[])
        } else {
            Vec::new()
        }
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
    let desc = rom_set.desc;
    let driving = desc.shortname.starts_with("blmbycar");
    let mut rom = rom_words(rom_set.require_region("maincpu")?);
    if desc.shortname == "blmbycar" {
        // Two pairs of data lines are crossed on this set's program ROMs.
        for w in &mut rom {
            *w = (*w & !0x0606) | ((*w & 0x0202) << 1) | ((*w & 0x0404) >> 1);
        }
    }
    let gfx = rom_set.require_region("sprites")?;
    let quarter = gfx.len() * 2;
    let planes = [quarter * 3, quarter * 2, quarter, 0];
    let layout = Layout { planes: &planes, halves: [0, 128], row: 8, stride: 256 };
    let tiles = Tiles::new(gfx, quarter / 256, &layout);
    let (top, size) = if driving { (0, (384, 256)) } else { (16, (384, 240)) };
    let spec = VideoSpec {
        tiles: TileFormat::Wrally,
        mixing: Mixing::Abm,
        columns: 64,
        left: 0,
        top,
        offsets: [(5, 1), (0, 0)],
        size,
    };
    let mut driver = AbmDriver {
        desc,
        cpu: M68kCpu::new(),
        board: Board {
            driving,
            rom,
            ram: vec![0; 0x2000],
            vram: vec![0; 0x2000],
            scroll: [0; 4],
            palette_ram: vec![0; 0x2000],
            palette: vec![[0, 0, 0, 0xFF]; 0x2000],
            sprites: vec![0; 0x1000],
            extra: vec![0; 0x1000],
            irqs: Irqs::default(),
            oki: BankedOki::new(rom_set.require_region("oki")?, 0x1_0000),
            clock: CLOCK,
            switches: DIPS.idle,
            test: false,
            sticks: 0xFFFF,
            wheel: 0x80,
            adc: 0,
            adc_clock: 0,
            busy: false,
        },
        video: Type1Video::new(spec, tiles),
        size,
        clock: FrameClock::new(CLOCK, 6_000),
        fb: Framebuffer::new(size.0 as u32, size.1 as u32),
        mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
        lever: LowHigh::default(),
    };
    driver.apply_config(config);
    driver.reset();
    Ok(Box::new(driver))
}
