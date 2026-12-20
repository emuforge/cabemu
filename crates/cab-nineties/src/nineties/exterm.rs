//! Premier's board for Exterminator: a TMS34010 that draws the background, and a second one, behind the
//! first one's host port, that draws what stands before it.
//!
//! A port of MAME 0.289's `src/mame/gottlieb/exterm.cpp` (BSD-3-Clause, Alex Pasadyn, Zsolt
//! Vasvari, Aaron Giles).

use cab_midway::midway::dma2::{
    LineTime, rgb555_to_rgba, tms_begin_scanline, tms_display_params, tms_end_scanline, tms_run,
};
use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_state::{StateIo, Stateful};
use forge_tms34010::{Bus, Tms34010, hstctl, io_reg};

use super::exterm_sound::{CLOCK as SOUND_CLOCK, Sound};
use super::kit::{low_bits, rams};
use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput, VideoFrame};

/// The driver's name.
pub const DRIVER_ID: &str = "exterm";

const SIZE: (usize, usize) = (256, 240);
/// Lines a frame, the first one of the picture, and the first line of vertical blank, with which a frame
/// here starts.
const LINES: u16 = 264;
const TOP: u16 = 16;
const VBLANK: u16 = 256;
/// Each TMS34010's cycles a line, which are the screen's pixels, and a second.
const LINE_CYCLES: u32 = 318;
const CLOCK: u64 = 5_000_000;
/// Cycles that one processor runs before the other while the two talk, and for how many lines after the
/// host port was used they may still.
const SLICE: u32 = 32;
const TALK: u16 = 4;
/// 16-bit words of each processor's video RAM and of its work RAM.
const VRAM: usize = 0x1_0000;
const MASTER_RAM: usize = 0x4_0000;
const SLAVE_RAM: usize = 0x8_0000;
/// Words that the shift registers take from the video RAM at once.
const SHIFT: usize = 256;

/// Copies a shift register's words out of `vram`, or into it.
fn shift(vram: &mut [u16], register: &mut [u16; SHIFT], addr: u32, load: bool) {
    let first = addr as usize >> 4 & (VRAM - 1);
    let last = (first + SHIFT).min(VRAM);
    let words = &mut vram[first..last];
    if load {
        register[..words.len()].copy_from_slice(words);
    } else {
        words.copy_from_slice(&register[..words.len()]);
    }
}

/// What the second processor sees.
struct SlaveBus {
    vram: Vec<u16>,
    ram: Vec<u16>,
    shift: Box<[u16; SHIFT]>,
}

impl Bus for SlaveBus {
    #[inline(always)]
    fn has_pure_reads(&self) -> bool {
        true
    }

    #[inline(always)]
    fn read_is_pure(&self, _addr: u32) -> bool {
        true
    }

    #[inline(always)]
    fn read_u16(&mut self, addr: u32) -> u16 {
        let word = addr as usize >> 4;
        if addr & 0x0400_0000 == 0 {
            self.vram[word & (VRAM - 1)]
        } else {
            self.ram[word & (SLAVE_RAM - 1)]
        }
    }

    #[inline(always)]
    fn write_u16(&mut self, addr: u32, val: u16) {
        let word = addr as usize >> 4;
        if addr & 0x0400_0000 == 0 {
            self.vram[word & (VRAM - 1)] = val;
        } else {
            self.ram[word & (SLAVE_RAM - 1)] = val;
        }
    }

    fn shiftreg_read(&mut self, addr: u32) -> bool {
        let video = addr & 0x0400_0000 == 0;
        if video {
            shift(&mut self.vram, &mut self.shift, addr, true);
        }
        video
    }

    fn shiftreg_write(&mut self, addr: u32) -> bool {
        let video = addr & 0x0400_0000 == 0;
        if video {
            shift(&mut self.vram, &mut self.shift, addr, false);
        }
        video
    }
}

/// The second processor, which starts when the first one ends its halt.
struct Slave {
    cpu: Tms34010,
    bus: SlaveBus,
    /// It has not read its reset vector yet.
    waiting: bool,
}

impl Slave {
    fn reset(&mut self) {
        self.cpu.reset(&mut self.bus);
        self.cpu.io[io_reg::HSTCTLH] = hstctl::HLT;
        self.waiting = true;
    }

    fn host_write(&mut self, reg: u8, val: u16) {
        self.cpu.host_write(&mut self.bus, reg, val);
        if self.waiting && !self.cpu.is_halted() {
            self.waiting = false;
            self.cpu.pc = self.cpu.read_field(&mut self.bus, 0xFFFF_FFE0, 32, false) & !15;
        }
    }
}

/// What the first processor sees.
struct Board {
    rom: Vec<u16>,
    vram: Vec<u16>,
    ram: Vec<u16>,
    shift: Box<[u16; SHIFT]>,
    palette: Vec<u16>,
    colours: Vec<[u8; 4]>,
    nvram: Vec<u8>,
    slave: Slave,
    sound: Sound,
    /// Lines for which the two processors may still talk.
    talk: u16,
    ports: [u16; 2],
    switches: u16,
    /// How far each player's knob turned since the program last cleared its counter.
    turned: [u8; 2],
    output: u16,
}

impl Board {
    #[inline(never)]
    fn read_parts(&mut self, addr: u32) -> u16 {
        let word = addr as usize >> 4;
        match addr >> 18 & 0x7F {
            0x00..=0x1F => unreachable!("the RAMs"),
            0x40..=0x4F => {
                self.talk = TALK;
                self.slave.cpu.host_read(&mut self.slave.bus, (addr >> 20) as u8 & 3)
            }
            n @ (0x50 | 0x51) => {
                let player = n as usize - 0x50;
                self.ports[player] & 0xC0FF | u16::from(self.turned[player]) << 8
            }
            0x52 => self.switches,
            0x60..=0x7F => self.palette[word & 0x7FF],
            _ => 0xFFFF,
        }
    }

    #[inline(never)]
    fn write_parts(&mut self, addr: u32, val: u16) {
        let word = addr as usize >> 4;
        match addr >> 18 & 0x7F {
            0x40..=0x4F => {
                self.talk = TALK;
                self.slave.host_write((addr >> 20) as u8 & 3, val);
            }
            0x54 => {
                let rose = val & !self.output;
                for (player, turned) in self.turned.iter_mut().enumerate() {
                    if rose >> player & 1 != 0 {
                        *turned = 0;
                    }
                }
                if rose & 0x2000 != 0 {
                    self.slave.reset();
                }
                self.output = val;
            }
            0x56 => self.sound.command(val as u8),
            0x60..=0x7F => {
                self.palette[word & 0x7FF] = val;
                self.colours[word & 0x7FF] = rgb555_to_rgba(val);
            }
            _ => {}
        }
    }

    /// Draws a line of the picture: the background's words from `row` and `column` on, and the other
    /// processor's bytes over them where they are not 0 and the background's colour does not begin
    /// with 111.
    fn line(&self, row: usize, column: usize, front: Option<(usize, usize)>, to: &mut [[u8; 4]]) {
        for (x, pixel) in to.iter_mut().enumerate() {
            let back = self.vram[row | (column + x) & 0xFF];
            let over = front.map_or(0, |(row, column)| {
                let pair = self.slave.bus.vram[row | (column + x / 2) & 0x7F];
                usize::from(if x & 1 == 0 { pair & 0xFF } else { pair >> 8 })
            });
            *pixel = if back & 0xE000 != 0xE000 && over != 0 {
                self.colours[over]
            } else if back & 0x8000 != 0 {
                self.colours[usize::from(back & 0x7FF)]
            } else {
                rgb555_to_rgba(back)
            };
        }
    }
}

impl Bus for Board {
    #[inline(always)]
    fn has_pure_reads(&self) -> bool {
        true
    }

    #[inline(always)]
    fn read_is_pure(&self, addr: u32) -> bool {
        let addr = addr & 0x03FF_FFFF;
        !(0x0100_0000..0x0200_0000).contains(&addr)
    }

    #[inline(always)]
    fn read_u16(&mut self, addr: u32) -> u16 {
        let word = addr as usize >> 4;
        match addr >> 24 & 3 {
            0 if addr & 0x80_0000 == 0 => self.vram[word & (VRAM - 1)],
            0 => self.ram[word & (MASTER_RAM - 1)],
            1 => self.read_parts(addr),
            2 => {
                let place = (word & 0x7FF) * 2;
                u16::from_le_bytes([self.nvram[place], self.nvram[place + 1]])
            }
            _ => self.rom[word & 0xF_FFFF],
        }
    }

    #[inline(always)]
    fn write_u16(&mut self, addr: u32, val: u16) {
        let word = addr as usize >> 4;
        match addr >> 24 & 3 {
            0 if addr & 0x80_0000 == 0 => self.vram[word & (VRAM - 1)] = val,
            0 => self.ram[word & (MASTER_RAM - 1)] = val,
            1 => self.write_parts(addr, val),
            2 => {
                let place = (word & 0x7FF) * 2;
                self.nvram[place..place + 2].copy_from_slice(&val.to_le_bytes());
            }
            _ => {}
        }
    }

    fn shiftreg_read(&mut self, addr: u32) -> bool {
        let video = addr & 0x0380_0000 == 0;
        if video {
            shift(&mut self.vram, &mut self.shift, addr, true);
        }
        video
    }

    fn shiftreg_write(&mut self, addr: u32) -> bool {
        let video = addr & 0x0380_0000 == 0;
        if video {
            shift(&mut self.vram, &mut self.shift, addr, false);
        }
        video
    }
}

/// The board.
struct ExtermDriver {
    desc: &'static RomSetDesc,
    cpu: Tms34010,
    board: Board,
    /// The program of each 6502.
    sound_roms: [Vec<u8>; 2],
    speed: u32,
    /// Both processors' time against the lines.
    time: [LineTime; 2],
    /// The board's time in cycles at stock speed, and what is left of a frame's samples.
    now: u64,
    samples: u64,
    fb: Framebuffer,
    mixer: AudioMixer,
}

impl ExtermDriver {
    /// Runs a line of both processors.
    fn run_line(&mut self) {
        for time in &mut self.time {
            time.begin(LINE_CYCLES * 16, self.speed);
        }
        loop {
            let most = if self.board.talk > 0 { SLICE } else { LINE_CYCLES };
            let cycles = self.time[0].next(most);
            if cycles > 0 {
                let done = tms_run("maincpu", &mut self.cpu, &mut self.board, cycles);
                self.time[0].spend(done);
            }
            let slave = &mut self.board.slave;
            let behind =
                self.time[1].next(LINE_CYCLES).saturating_sub(self.time[0].next(LINE_CYCLES));
            if behind > 0 {
                let done = if slave.cpu.is_halted() {
                    behind
                } else {
                    tms_run("slave", &mut slave.cpu, &mut slave.bus, behind)
                };
                self.time[1].spend(done);
            } else if cycles == 0 {
                break;
            }
        }
        self.board.talk = self.board.talk.saturating_sub(1);
    }
}

impl ArcadeDriver for ExtermDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "Premier (2x TMS34010 @ 40 MHz + 2x 6502 + YM2151 + DAC)".to_string()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, _render_audio: bool) {
        const KEYS: [(u16, u16); 8] = [
            (ArcadePad::COIN, 0x01),
            (ArcadePad::START, 0x02),
            (ArcadePad::UP, 0x04),
            (ArcadePad::DOWN, 0x08),
            (ArcadePad::LEFT, 0x10),
            (ArcadePad::RIGHT, 0x20),
            (ArcadePad::BTN2, 0x40),
            (ArcadePad::BTN1, 0x80),
        ];
        /// Counts a frame that the knob turns at the stick's end, and while a button turns it.
        const TURN: i32 = 10;
        for player in 0..2 {
            let pad = input.pads[player];
            self.board.ports[player] = low_bits(pad, &KEYS);
            let mut turn = input.axis_turn(player, 2, TURN);
            if pad.has(ArcadePad::BTN3) {
                turn -= TURN;
            }
            if pad.has(ArcadePad::BTN4) {
                turn += TURN;
            }
            if player == 0 {
                turn += input.pointer.dx as i32;
            }
            let turned = &mut self.board.turned[player];
            *turned = (i32::from(*turned) + turn.clamp(-31, 31)) as u8 & 0x3F;
        }
        if input.service_active || input.pads[0].has(ArcadePad::TEST) {
            self.board.ports[0] &= !0x8000;
        }

        for n in 0..LINES {
            let line = (VBLANK + n) % LINES;
            tms_begin_scanline(&mut self.cpu, line);
            tms_begin_scanline(&mut self.board.slave.cpu, line);
            let back = tms_display_params(&self.cpu, 1);
            let y = usize::from(line.wrapping_sub(TOP));
            if render_video && y < SIZE.1 {
                let front = tms_display_params(&self.board.slave.cpu, 1);
                let shown = front.enabled
                    && (front.veblnk..front.vsblnk).contains(&line)
                    && front.heblnk < front.hsblnk;
                // The low bits of the display address count the lines that one row of the memory gives.
                let io = &self.board.slave.cpu.io;
                let of_row = io[io_reg::DPYSTRT].wrapping_sub(io[io_reg::DPYADR]) & 3;
                let front = shown.then(|| {
                    let row = (usize::from(front.rowaddr) << 8) + (usize::from(of_row) << 7);
                    (row & 0xFF80, usize::from(front.coladdr) >> 1)
                });
                let first = y * SIZE.0;
                let to = &mut self.fb.rgba_mut().as_chunks_mut::<4>().0[first..first + SIZE.0];
                if back.enabled {
                    let row = usize::from(back.rowaddr) << 8 & 0xFF00;
                    self.board.line(row, usize::from(back.coladdr), front, to);
                } else {
                    to.fill([0, 0, 0, 255]);
                }
            }
            self.run_line();
            self.now += u64::from(LINE_CYCLES);
            self.board.sound.run_to(self.now * SOUND_CLOCK / CLOCK);
            tms_end_scanline(&mut self.cpu, line);
            tms_end_scanline(&mut self.board.slave.cpu, line);
        }

        let due = u64::from(LINES) * u64::from(LINE_CYCLES) * u64::from(DEFAULT_SAMPLE_RATE)
            + self.samples;
        self.samples = due % CLOCK;
        self.mixer.begin_frame((due / CLOCK) as usize);
        self.board.sound.mix(&mut self.mixer);
        let _ = self.mixer.finish_frame(false);
    }

    fn left_stick_is_pad(&self) -> bool {
        true
    }

    fn reset(&mut self) {
        let b = &mut self.board;
        for ram in
            [&mut b.vram, &mut b.ram, &mut b.palette, &mut b.slave.bus.vram, &mut b.slave.bus.ram]
        {
            ram.fill(0);
        }
        b.colours.fill([0, 0, 0, 255]);
        (*b.shift, *b.slave.bus.shift) = ([0; SHIFT], [0; SHIFT]);
        (b.talk, b.turned, b.output) = (0, [0; 2], 0);
        b.slave.reset();
        b.sound = Sound::new(&self.sound_roms[0], &self.sound_roms[1]);
        self.cpu.reset(b);
        self.time = [LineTime::default(); 2];
        (self.now, self.samples) = (0, 0);
        self.mixer.reset();
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: SIZE.0 as u32, height: SIZE.1 as u32, rgba: self.fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.speed = config.cpu_speed_percent.clamp(25, 400);
        let mut switches = if config.dip_a != 0 { config.dip_a } else { 0xFF };
        if config.free_play {
            switches &= !0x80;
        }
        self.board.switches = 0xFF00 | u16::from(switches);
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"EXTM", 1, |io, _| {
            self.cpu.state(io);
            let b = &mut self.board;
            let s = &mut b.slave;
            s.cpu.state(io);
            s.waiting.state(io);
            let words =
                &mut [&mut b.vram, &mut b.ram, &mut b.palette, &mut s.bus.vram, &mut s.bus.ram];
            if !rams(io, words) {
                return;
            }
            b.shift.state(io);
            s.bus.shift.state(io);
            io.bytes(&mut b.nvram);
            b.sound.state(io);
            b.talk.state(io);
            b.turned.state(io);
            b.output.state(io);
            for time in &mut self.time {
                time.state(io);
            }
            self.now.state(io);
            self.samples.state(io);
            if io.loading() {
                for (colour, &word) in b.colours.iter_mut().zip(&b.palette) {
                    *colour = rgb555_to_rgba(word);
                }
            }
        });
    }

    fn nvram(&self) -> Option<&[u8]> {
        Some(&self.board.nvram)
    }

    fn load_nvram(&mut self, data: &[u8]) {
        if data.len() == self.board.nvram.len() {
            self.board.nvram.copy_from_slice(data);
        }
    }

    fn system_ram_words(&self) -> Option<&[u16]> {
        Some(&self.board.ram)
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
    let words = rom_set.require_region("maincpu")?.as_chunks::<2>().0;
    let mut rom: Vec<u16> = words.iter().map(|&b| u16::from_le_bytes(b)).collect();
    rom.resize(0x10_0000, 0);
    let sound_roms = [
        rom_set.require_region("p5sound:audiocpu")?.to_vec(),
        rom_set.require_region("p5sound:speechcpu")?.to_vec(),
    ];
    let mut driver = ExtermDriver {
        desc: rom_set.desc,
        cpu: Tms34010::new(),
        board: Board {
            rom,
            vram: vec![0; VRAM],
            ram: vec![0; MASTER_RAM],
            shift: Box::new([0; SHIFT]),
            palette: vec![0; 0x800],
            colours: vec![[0, 0, 0, 255]; 0x800],
            nvram: vec![0; 0x1000],
            slave: Slave {
                cpu: Tms34010::new(),
                bus: SlaveBus {
                    vram: vec![0; VRAM],
                    ram: vec![0; SLAVE_RAM],
                    shift: Box::new([0; SHIFT]),
                },
                waiting: true,
            },
            sound: Sound::new(&sound_roms[0], &sound_roms[1]),
            talk: 0,
            ports: [0xFFFF; 2],
            switches: 0xFFFF,
            turned: [0; 2],
            output: 0,
        },
        sound_roms,
        speed: 100,
        time: [LineTime::default(); 2],
        now: 0,
        samples: 0,
        fb: Framebuffer::new(SIZE.0 as u32, SIZE.1 as u32),
        mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
    };
    driver.apply_config(config);
    driver.reset();
    Ok(Box::new(driver))
}
