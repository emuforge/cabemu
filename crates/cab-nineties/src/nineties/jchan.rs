//! Kaneko's board of Jackie Chan: two 68000 at 16 MHz that share 16 KiB, a Toybox MCU, a VIEW2 with two maps of
//! 16x16 tiles, two RLE sprite chips of Super Kaneko Nova's kind whose pixels are mixed by priority, and a YMZ280B.
//!
//! A port of MAME 0.289's `src/mame/kaneko/jchan.cpp` (BSD-3-Clause, David Haywood),
//! on `cab_shmup16`'s VIEW2, Toybox and RLE sprites.

use cab_board::m68k::{self, Irqs};
use cab_gaelco::gaelco::common::{FrameClock, byte_lane, byte_of, merge, pal5, rom_words};
use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::levels::{YMZ280B, route};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use cab_shmup16::shmup16::cave::eeprom93c46::Eeprom93c46;
use cab_shmup16::shmup16::kaneko::{KanekoRleSprites, KanekoToybox, KanekoView2};
use forge_m68000::Cpu;
use forge_state::{StateIo, Stateful};
use forge_ymz280b::Ymz280b;

use super::kit::low_bits;
use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput, VideoFrame};

/// The driver's name.
pub const DRIVER_ID: &str = "jchan";

const CLOCK: u64 = 16_000_000;
/// 261 lines of 460 pixels at 7.159 MHz.
const LINES: u64 = 261;
const PIXEL_HZ: u64 = 7_159_090;
const SIZE: (usize, usize) = (320, 240);
/// Where a frame starts: vertical blank, line 240.
const BLANK: u64 = 240;
/// The YMZ280B makes a sample each 384 cycles of its 16 MHz.
const YMZ_RATE: u64 = 16_000_000 / 384;

/// Everything on the board.
struct Board {
    main_rom: Vec<u16>,
    sub_rom: Vec<u16>,
    main_ram: Vec<u16>,
    sub_ram: Vec<u16>,
    /// The MCU's RAM, as bytes from the top of each word.
    mcu_ram: Vec<u8>,
    shared: Vec<u16>,
    sprite_ram: [Vec<u16>; 2],
    sprite_regs: [[u16; 0x20]; 2],
    palette: Vec<u16>,
    colours: Vec<[u8; 4]>,
    view2: KanekoView2,
    toybox: KanekoToybox,
    eeprom: Eeprom93c46,
    ymz: Ymz280b,
    ymz_rom: Vec<u8>,
    ymz_made: u64,
    ymz_out: Vec<i16>,
    /// Whether the sub CPU takes the line interrupts.
    sub_lines: bool,
    irqs: [Irqs; 2],
    clock: u64,
    ports: [u16; 4],
    dsw: u16,
}

impl Board {
    fn ymz_to(&mut self, at: u64) {
        let to = (u128::from(at) * u128::from(YMZ_RATE) / u128::from(self.clock)) as u64;
        while self.ymz_made < to {
            let (l, r) = self.ymz.step_sample_stereo(&self.ymz_rom);
            self.ymz_out.extend([l, r]);
            self.ymz_made += 1;
        }
    }

    fn set_colour(&mut self, n: usize) {
        let w = self.palette[n];
        self.colours[n] = [pal5(w >> 5), pal5(w >> 10), pal5(w), 255];
    }

    fn main_read(&mut self, addr: u32) -> u16 {
        let a = addr as usize & 0xFF_FFFE;
        match a {
            0..=0x1F_FFFF => self.main_rom.get(a >> 1).copied().unwrap_or(0xFFFF),
            0x20_0000..=0x20_FFFF => self.main_ram[(a >> 1) & 0x7FFF],
            0x30_0000..=0x30_FFFF => {
                u16::from_be_bytes([self.mcu_ram[a & 0xFFFF], self.mcu_ram[(a & 0xFFFF) + 1]])
            }
            0x37_0000 => 0,
            0x40_0000..=0x40_3FFF => self.shared[(a >> 1) & 0x1FFF],
            0x50_0000..=0x50_3FFF => self.sprite_ram[0][(a >> 1) & 0x1FFF],
            0x60_0000..=0x60_003F => self.sprite_regs[0][(a >> 1) & 0x1F],
            0x70_0000..=0x70_FFFF => self.palette[(a >> 1) & 0x7FFF],
            0xF0_0000..=0xF0_0007 => self.ports[(a >> 1) & 3],
            _ => 0xFFFF,
        }
    }

    fn main_write(&mut self, addr: u32, val: u16, mask: u16, at: u64) {
        let a = addr as usize & 0xFF_FFFE;
        match a {
            0x20_0000..=0x20_FFFF => merge(&mut self.main_ram[(a >> 1) & 0x7FFF], val, mask),
            0x30_0000..=0x30_FFFF => {
                let o = a & 0xFFFF;
                let mut w = u16::from_be_bytes([self.mcu_ram[o], self.mcu_ram[o + 1]]);
                merge(&mut w, val, mask);
                [self.mcu_ram[o], self.mcu_ram[o + 1]] = w.to_be_bytes();
            }
            0x33_0000 | 0x34_0000 | 0x35_0000 | 0x36_0000 => {
                let n = (a - 0x33_0000) >> 16;
                self.toybox.write_com(n, val, mask, &mut self.mcu_ram, &mut self.eeprom, self.dsw);
            }
            0x40_0000..=0x40_3FFF => {
                merge(&mut self.shared[(a >> 1) & 0x1FFF], val, mask);
                // The main CPU's command to the sub CPU.
                if a == 0x40_3FFE {
                    self.irqs[1].raise(4, at);
                }
            }
            0x50_0000..=0x50_3FFF => merge(&mut self.sprite_ram[0][(a >> 1) & 0x1FFF], val, mask),
            0x60_0000..=0x60_003F => merge(&mut self.sprite_regs[0][(a >> 1) & 0x1F], val, mask),
            0x70_0000..=0x70_FFFF => {
                let n = (a >> 1) & 0x7FFF;
                merge(&mut self.palette[n], val, mask);
                self.set_colour(n);
            }
            0xF0_0000 => self.sub_lines = val & 0x8000 != 0,
            _ => {}
        }
    }

    fn sub_read(&mut self, addr: u32) -> u16 {
        let a = addr as usize & 0xFF_FFFE;
        match a {
            0..=0xF_FFFF => self.sub_rom.get(a >> 1).copied().unwrap_or(0xFFFF),
            0x10_0000..=0x10_FFFF => self.sub_ram[(a >> 1) & 0x7FFF],
            0x40_0000..=0x40_3FFF => self.shared[(a >> 1) & 0x1FFF],
            0x50_0000..=0x50_3FFF => self.view2.vram_read16(a & 0x3FFF),
            0x60_0000..=0x60_001F => self.view2.regs_read16(a & 0x1F),
            0x70_0000..=0x70_3FFF => self.sprite_ram[1][(a >> 1) & 0x1FFF],
            0x78_0000..=0x78_003F => self.sprite_regs[1][(a >> 1) & 0x1F],
            _ => 0xFFFF,
        }
    }

    fn sub_write(&mut self, addr: u32, val: u16, mask: u16, at: u64) {
        let a = addr as usize & 0xFF_FFFE;
        match a {
            0x10_0000..=0x10_FFFF => merge(&mut self.sub_ram[(a >> 1) & 0x7FFF], val, mask),
            0x40_0000..=0x40_3FFF => {
                merge(&mut self.shared[(a >> 1) & 0x1FFF], val, mask);
                // The sub CPU's answer to the main one.
                if a == 0x40_0000 {
                    self.irqs[0].raise(3, at);
                }
            }
            0x50_0000..=0x50_3FFF => self.view2.vram_write16(a & 0x3FFF, val, mask),
            0x60_0000..=0x60_001F => self.view2.regs_write16(a & 0x1F, val, mask),
            0x70_0000..=0x70_3FFF => merge(&mut self.sprite_ram[1][(a >> 1) & 0x1FFF], val, mask),
            0x78_0000..=0x78_003F => merge(&mut self.sprite_regs[1][(a >> 1) & 0x1F], val, mask),
            0x80_0000..=0x80_0003 if mask & 0xFF != 0 => {
                self.ymz_to(at);
                self.ymz.write_port((a >> 1) as u8 & 1, val as u8);
            }
            _ => {}
        }
    }
}

/// One of the two CPUs' view of the board.
struct Side<'a, const SUB: bool>(&'a mut Board);

impl<const SUB: bool> Side<'_, SUB> {
    #[inline(always)]
    fn word(&mut self, addr: u32) -> u16 {
        if SUB { self.0.sub_read(addr) } else { self.0.main_read(addr) }
    }

    #[inline(always)]
    fn put(&mut self, addr: u32, val: u16, mask: u16, at: u64) {
        if SUB {
            self.0.sub_write(addr, val, mask, at)
        } else {
            self.0.main_write(addr, val, mask, at)
        }
    }

    fn irqs(&mut self) -> &mut Irqs {
        &mut self.0.irqs[usize::from(SUB)]
    }
}

impl<const SUB: bool> forge_m68000::Bus for Side<'_, SUB> {
    #[inline(always)]
    fn read_byte(&mut self, addr: u32, _at: u64) -> u8 {
        byte_of(self.word(addr), addr)
    }

    #[inline(always)]
    fn read_word(&mut self, addr: u32, _at: u64) -> u16 {
        self.word(addr)
    }

    #[inline(always)]
    fn write_byte(&mut self, addr: u32, val: u8, at: u64) {
        let (val, mask) = byte_lane(addr, val);
        self.put(addr, val, mask, at);
    }

    #[inline(always)]
    fn write_word(&mut self, addr: u32, val: u16, at: u64) {
        self.put(addr, val, 0xFFFF, at);
    }

    fn ipl(&mut self, at: u64) -> u8 {
        self.irqs().ipl(at.saturating_sub(4))
    }

    fn ipl_sampled(&mut self, sample: u64, _at: u64) -> u8 {
        self.irqs().ipl(sample)
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        self.irqs().next(at)
    }

    fn acknowledge_interrupt(&mut self, level: u8, _at: u64) -> Option<u8> {
        self.irqs().clear(level);
        None
    }

    /// Within a CPU's slice of a line the other one does not run, so the RAM they share holds still too; the
    /// MCU's RAM changes only with the main CPU's own writes.
    #[inline(always)]
    fn read_is_pure(&self, addr: u32) -> bool {
        let a = addr as usize & 0xFF_FFFF;
        let shared = (0x40_0000..0x40_4000).contains(&a);
        if SUB {
            a < 0x11_0000 || shared
        } else {
            a < 0x21_0000 || shared || (0x30_0000..0x31_0000).contains(&a)
        }
    }
}

/// The board.
struct JchanDriver {
    desc: &'static RomSetDesc,
    cpus: [Cpu; 2],
    board: Board,
    sprites: [KanekoRleSprites; 2],
    /// The sprite RAM as the chips take it at vertical blank, a frame late.
    shown: [Vec<u32>; 2],
    clock: FrameClock,
    primap: Vec<u8>,
    fb: Framebuffer,
    mixer: AudioMixer,
}

impl JchanDriver {
    fn render(&mut self) {
        let b = &self.board;
        let fb = self.fb.rgba_mut();
        let back = b.colours[0x7F00];
        for px in fb.as_chunks_mut::<4>().0 {
            *px = back;
        }
        self.primap.fill(0);
        for pri in 0..8 {
            b.view2.render_tilemap(
                pri,
                pri,
                0,
                0,
                SIZE.0,
                SIZE.1,
                &b.colours,
                fb,
                &mut self.primap,
            );
        }
        for (chip, sprites) in self.sprites.iter_mut().enumerate() {
            let regs: [u32; 0x10] = std::array::from_fn(|n| {
                u32::from(b.sprite_regs[chip][n * 2 + 1]) << 16
                    | u32::from(b.sprite_regs[chip][n * 2])
            });
            sprites.draw_sprites(&self.shown[chip], &regs, SIZE.0, SIZE.1);
        }
        let [one, two] = &self.sprites;
        let pixels = fb.as_chunks_mut::<4>().0;
        for y in 0..SIZE.1 {
            let (s1, s2) = (&one.bitmap[y * 512..][..SIZE.0], &two.bitmap[y * 512..][..SIZE.0]);
            let row = y * SIZE.0;
            for x in 0..SIZE.0 {
                let (p1, p2) = (s1[x], s2[x]);
                let (r1, r2) = (p1 >> 14, p2 >> 14);
                let tile = u16::from(self.primap[row + x] >> 1);
                // The chip of the higher priority that is not behind the maps, the second one on a tie.
                let first = (r1 >= tile, r2 >= tile);
                let order = match first {
                    (true, true) if r2 >= r1 => [p2, p1],
                    (true, true) => [p1, p2],
                    (true, false) => [p1, 0],
                    (false, true) => [p2, 0],
                    (false, false) => [0, 0],
                };
                if let Some(&p) = order.iter().find(|&&p| p & 0xFF != 0) {
                    pixels[row + x] = b.colours[usize::from(p & 0x3FFF | 0x4000)];
                    self.primap[row + x] = ((p >> 14) << 1) as u8;
                }
            }
        }
    }
}

impl ArcadeDriver for JchanDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "Kaneko (2x MC68000 @ 16 MHz + Toybox + VIEW2 + 2x RLE sprites + YMZ280B)".to_string()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, _render_audio: bool) {
        const KEYS: [(u16, u16); 7] = [
            (ArcadePad::UP, 0x0100),
            (ArcadePad::DOWN, 0x0200),
            (ArcadePad::LEFT, 0x0400),
            (ArcadePad::RIGHT, 0x0800),
            (ArcadePad::BTN1, 0x1000),
            (ArcadePad::BTN2, 0x2000),
            (ArcadePad::BTN3, 0x4000),
        ];
        let [p1, p2] = [input.pads[0], input.pads[1]];
        let b = &mut self.board;
        // The low bytes are not wired: MAME reads them as 0.
        b.ports[0] = low_bits(p1, &KEYS);
        b.ports[1] = low_bits(p2, &KEYS);
        b.ports[2] = low_bits(
            p1,
            &[(ArcadePad::START, 0x100), (ArcadePad::COIN, 0x400), (ArcadePad::SERVICE, 0x4000)],
        ) & low_bits(p2, &[(ArcadePad::START, 0x200), (ArcadePad::COIN, 0x800)]);
        // Button 4 of each player, with the switches' layout of four buttons.
        b.ports[3] =
            low_bits(p1, &[(ArcadePad::BTN4, 0x100)]) & low_bits(p2, &[(ArcadePad::BTN4, 0x400)]);
        for port in &mut b.ports {
            *port &= 0xFF00;
        }
        let test = input.service_active || p1.has(ArcadePad::TEST);
        b.dsw = b.dsw & !0x100 | if test { 0 } else { 0x100 };

        let (start, end) = self.clock.bounds(self.cpus[0].cycles());
        let first = start.unwrap_or(0);
        let line_at = |n: u64| first + (end - first) * n / LINES;
        for n in 0..LINES {
            let line = (n + BLANK) % LINES;
            let at = FrameClock::irq_at(line_at(n));
            let b = &mut self.board;
            match line {
                BLANK => {
                    for (shown, ram) in self.shown.iter_mut().zip(&b.sprite_ram) {
                        for (to, w) in shown.iter_mut().zip(ram.as_chunks::<2>().0) {
                            *to = u32::from(w[1]) << 16 | u32::from(w[0]);
                        }
                    }
                    b.irqs[0].raise(1, at);
                    if b.sub_lines {
                        b.irqs[1].raise(1, at);
                    }
                }
                249 if b.sub_lines => b.irqs[1].raise(2, at),
                11 => {
                    b.irqs[0].raise(2, at);
                    if b.sub_lines {
                        b.irqs[1].raise(3, at);
                    }
                }
                _ => {}
            }
            let until = line_at(n + 1);
            for cpu in &mut self.cpus {
                cpu.invalidate_irq_cache();
            }
            let [main, sub] = &mut self.cpus;
            crate::trace::run_m68k(main, &mut Side::<false>(&mut self.board), until, |_| true);
            sub.invalidate_irq_cache();
            crate::trace::run_m68k_as(
                "sub",
                sub,
                &mut Side::<true>(&mut self.board),
                until,
                |_| true,
            );
        }
        let b = &mut self.board;
        b.ymz_to(end);
        self.mixer.begin_frame(self.clock.out_samples());
        self.mixer.mix_resampled_stereo(&b.ymz_out, route(1.0, YMZ280B));
        b.ymz_out.clear();
        let _ = self.mixer.finish_frame(false);
        if render_video {
            self.render();
        }
    }

    fn reset(&mut self) {
        let b = &mut self.board;
        for ram in [&mut b.main_ram, &mut b.sub_ram, &mut b.shared, &mut b.palette] {
            ram.fill(0);
        }
        for ram in &mut b.sprite_ram {
            ram.fill(0);
        }
        b.mcu_ram.fill(0);
        b.sprite_regs = [[0; 0x20]; 2];
        b.colours.fill([0, 0, 0, 255]);
        b.view2.reset();
        b.toybox.reset();
        b.ymz.reset();
        b.sub_lines = false;
        b.irqs = [Irqs::default(), Irqs::default()];
        for shown in &mut self.shown {
            shown.fill(0);
        }
        for sprites in &mut self.sprites {
            sprites.reset();
        }
        let [main, sub] = &mut self.cpus;
        m68k::reset(main, &mut Side::<false>(&mut self.board));
        m68k::reset(sub, &mut Side::<true>(&mut self.board));
        let b = &mut self.board;
        b.ymz_made =
            (u128::from(main.cycles()) * u128::from(YMZ_RATE) / u128::from(b.clock)) as u64;
        b.ymz_out.clear();
        self.clock.reset();
        self.mixer.reset();
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: SIZE.0 as u32, height: SIZE.1 as u32, rgba: self.fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.clock.set_speed(config.cpu_speed_percent);
        self.board.clock = self.clock.now();
        // Demo sounds, no blood, the layout of four buttons; free play is switch 5.
        self.board.dsw = 0xDB00 & if config.free_play { !0x1000 } else { 0xFFFF };
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"JCHN", 1, |io, _| {
            for cpu in &mut self.cpus {
                cpu.state(io);
            }
            let b = &mut self.board;
            for ram in [&mut b.main_ram, &mut b.sub_ram, &mut b.shared, &mut b.palette] {
                for w in ram.iter_mut() {
                    w.state(io);
                }
            }
            for ram in &mut b.sprite_ram {
                for w in ram.iter_mut() {
                    w.state(io);
                }
            }
            io.bytes(&mut b.mcu_ram);
            for regs in &mut b.sprite_regs {
                regs.state(io);
            }
            b.view2.state(io);
            b.toybox.state(io);
            b.eeprom.state(io);
            b.ymz.state(io);
            b.ymz_made.state(io);
            b.sub_lines.state(io);
            for irqs in &mut b.irqs {
                irqs.held.state(io);
                irqs.at.state(io);
            }
            for shown in &mut self.shown {
                for w in shown.iter_mut() {
                    w.state(io);
                }
            }
            for sprites in &mut self.sprites {
                sprites.state(io);
            }
            self.clock.state(io);
            if io.loading() {
                for n in 0..b.palette.len() {
                    b.set_colour(n);
                }
            }
        });
    }

    fn nvram(&self) -> Option<&[u8]> {
        Some(self.board.eeprom.data())
    }

    fn load_nvram(&mut self, data: &[u8]) {
        if !data.is_empty() {
            self.board.eeprom.load_bytes(data);
        }
    }

    fn system_ram_words(&self) -> Option<&[u16]> {
        Some(&self.board.main_ram)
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
    // The first MiB of the samples shows again in the second.
    let mut samples = region("ymz")?.to_vec();
    samples.copy_within(..0x10_0000, 0x10_0000);
    let mut driver = JchanDriver {
        desc: rom_set.desc,
        cpus: [Cpu::new(), Cpu::new()],
        board: Board {
            main_rom: rom_words(region("maincpu")?),
            sub_rom: rom_words(region("sub")?),
            main_ram: vec![0; 0x8000],
            sub_ram: vec![0; 0x8000],
            mcu_ram: vec![0; 0x1_0000],
            shared: vec![0; 0x2000],
            sprite_ram: [vec![0; 0x2000], vec![0; 0x2000]],
            sprite_regs: [[0; 0x20]; 2],
            palette: vec![0; 0x8000],
            colours: vec![[0, 0, 0, 255]; 0x8000],
            view2: KanekoView2::new(region("view2")?.to_vec(), 0, 33, 11, 320, 240, false),
            toybox: KanekoToybox::new(region("mcudata")?.to_vec(), false, false),
            eeprom: Eeprom93c46::new(false),
            ymz: Ymz280b::new(),
            ymz_rom: samples,
            ymz_made: 0,
            ymz_out: Vec::new(),
            sub_lines: false,
            irqs: [Irqs::default(), Irqs::default()],
            clock: CLOCK,
            ports: [0xFFFF; 4],
            dsw: 0xDB00,
        },
        sprites: [
            KanekoRleSprites::new(region("spritegen1")?.to_vec()),
            KanekoRleSprites::new(region("spritegen2")?.to_vec()),
        ],
        shown: [vec![0; 0x1000], vec![0; 0x1000]],
        clock: FrameClock::with_unit(CLOCK, PIXEL_HZ * 1000 / (460 * LINES), 1000),
        primap: vec![0; SIZE.0 * SIZE.1],
        fb: Framebuffer::new(SIZE.0 as u32, SIZE.1 as u32),
        mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
    };
    driver.apply_config(config);
    driver.reset();
    Ok(Box::new(driver))
}
