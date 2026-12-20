//! The sound boards of Leland's games from Redline Racer on: an 80186 that feeds 8-bit DACs, most at
//! the pace of 8254 timers, two of them by DMA. From MAME 0.289's `cinematronics/leland_a.cpp`
//! (BSD-3-Clause, Aaron Giles and Paul Leaman).

use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Stream};
use forge_state::{StateIo, Stateful};
use forge_v30::{Bus, I80186, i80186::Peripherals};
use forge_ym2151::Ym2151;

/// The 80186's clock.
pub const CLOCK: u64 = 8_000_000;
/// Samples a second made here.
const RATE: u64 = 48_000;

/// The board's version.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Redline Racer: eight DACs and three timers.
    Redline,
    /// Quarterback to Pig Out: six DACs, two timers and a 10-bit DAC.
    Leland,
    /// Ataxx: three DACs, one timer and a 10-bit DAC.
    Ataxx,
    /// Indy Heat and others: as Ataxx, with a YM2151 and a DAC that plays a ROM by itself.
    Wsf,
}

/// Parts of a CPU clock in which the 8254s' time is kept: their clocks are 2 and 8/7 of it.
const PARTS: u64 = 7;

/// A counter of an 8254, as far as the board needs it: when its output rises.
#[derive(Clone, Copy, Debug, Default)]
struct Counter {
    mode: u8,
    latch: u16,
    /// Which bytes a write gives: 1 the low one, 2 the high one, 3 both in turn.
    access: u8,
    high: bool,
    /// The next rise in [`PARTS`], or 0 for none.
    rise: u64,
}

forge_state::state_struct!(Counter { mode, latch, access, high, rise });

impl Counter {
    fn period(&self, tick: u64) -> u64 {
        tick * if self.latch == 0 { 0x1_0000 } else { u64::from(self.latch) }
    }

    /// Whether the output rose by `now`.
    fn advance(&mut self, now: u64, tick: u64) -> bool {
        if self.rise == 0 || self.rise > now {
            return false;
        }
        if matches!(self.mode, 2 | 3) {
            let period = self.period(tick);
            self.rise += period;
            if self.rise <= now {
                self.rise = now + period;
            }
        } else {
            self.rise = 0;
        }
        true
    }

    fn write(&mut self, value: u8, now: u64, tick: u64) {
        let shift = if self.high { 8 } else { 0 };
        let kept = if self.access == 3 && self.high { self.latch & 0xFF } else { 0 };
        self.latch = kept | u16::from(value) << shift;
        self.high = if self.access == 3 { !self.high } else { self.access == 2 };
        if self.access == 3 && self.high {
            return;
        }
        // A running rate takes its new count from its next rise.
        if self.rise == 0 || !matches!(self.mode, 2 | 3) {
            self.rise = now + self.period(tick);
        }
    }
}

/// What the 80186's bus reaches.
struct Board {
    kind: Kind,
    rom: Vec<u8>,
    ram: Box<[u8; 0x4000]>,
    chip: Peripherals,
    counters: [Counter; 9],
    /// The DMA channels' request pins.
    asks: [bool; 2],
    /// The clocks of the DACs that came and that no write answered.
    active: u8,
    command: u16,
    response: u16,
    /// The `TEST` pin.
    test: bool,
    dacs: [u8; 8],
    volumes: [u8; 8],
    dac9: u16,
    /// The ROM that the fourth DAC of Indy Heat's board plays, from where to where, and whether it does.
    ext: Vec<u8>,
    ext_at: [u32; 2],
    ext_on: bool,
    music: Option<Box<Ym2151>>,
    /// The YM2151's samples made, and its current one.
    music_made: u64,
    music_level: f32,
    /// The CPU's time, as of the last run.
    now: u64,
    /// The run should end: something changed that decides how far it goes.
    stop: bool,
    /// A level of 1 in the output: MAME plays the older boards at half of it, as their AY-3-8910 has
    /// a speaker of its own there.
    loud: f32,
    level: f32,
    /// The level summed over time since the last sample, and the time up to which it is.
    sum: f32,
    heard: u64,
    samples: u64,
    rest: f32,
    out: Vec<i16>,
}

impl Board {
    /// The level of all DACs, 1 being MAME's full scale.
    fn mix_level(&self) -> f32 {
        let dacs: f32 = self
            .dacs
            .iter()
            .zip(self.volumes)
            .map(|(&d, v)| (f32::from(d) - 128.0) / 128.0 * f32::from(v) / 128.0)
            .sum();
        dacs * 0.2 + (f32::from(self.dac9 & 0x3FF) - 512.0) / 512.0 + self.music_level
    }

    /// Brings the sound to clock `now`.
    fn hear(&mut self, now: u64) {
        while self.heard < now {
            let edge = (self.samples + 1) * CLOCK / RATE;
            let to = edge.min(now);
            self.sum += self.level * (to - self.heard) as f32;
            self.heard = to;
            if to == edge {
                let v = self.sum / (edge - self.samples * CLOCK / RATE) as f32;
                self.sum = 0.0;
                self.samples += 1;
                // The output's capacitor, at about 10 Hz: a guess.
                let v = v - self.rest;
                self.rest += v * (std::f32::consts::TAU * 10.0 / RATE as f32);
                self.out.push((v * self.loud) as i16);
                if let Some(m) = &mut self.music {
                    // It makes a sample in 64 of its 4 MHz clocks.
                    while (self.music_made + 1) * 128 <= edge {
                        self.music_made += 1;
                        let (l, r) = m.step_sample();
                        self.music_level = (f32::from(l) + f32::from(r)) * (0.4 / 8_192.0);
                    }
                    self.level = self.mix_level();
                }
            }
        }
    }

    fn heard_at(&mut self, change: impl FnOnce(&mut Self)) {
        self.hear(self.now);
        change(self);
        self.level = self.mix_level();
    }

    const fn tick(&self) -> u64 {
        if matches!(self.kind, Kind::Redline) { 8 } else { 14 }
    }

    /// Where counter `n` goes: the DMA channels' requests and the DACs' clocks.
    fn clock_out(&mut self, n: usize) {
        match (self.kind, n) {
            (_, 0 | 1) => self.asks[n] = true,
            (_, 2) => self.active |= 4,
            (Kind::Redline, 6) => self.active |= 1 << 5,
            (Kind::Redline | Kind::Leland, 3 | 4) | (Kind::Leland, 5) => self.active |= 1 << n,
            _ => {}
        }
    }

    /// Brings the timers to the CPU's time.
    fn advance(&mut self) {
        let rose = self.chip.advance(self.now);
        if rose & 1 != 0 && self.kind != Kind::Redline {
            self.active |= 1 << 6;
        }
        if rose & 2 != 0 && self.kind == Kind::Wsf {
            if self.ext_on && self.ext_at[0] < self.ext_at[1] {
                let v = self.ext.get(self.ext_at[0] as usize).copied().unwrap_or(0);
                self.ext_at[0] += 1;
                self.heard_at(|b| b.dacs[3] = v);
            }
            self.active |= 1 << 3;
        }
        let (now, tick) = (self.now * PARTS, self.tick());
        for n in 0..9 {
            if self.counters[n].advance(now, tick) {
                self.clock_out(n);
            }
        }
    }

    /// The next time at which a timer does something.
    fn next(&self) -> u64 {
        let pits = self.counters.iter().filter(|c| c.rise != 0).map(|c| c.rise.div_ceil(PARTS));
        pits.chain(self.chip.next_event()).min().unwrap_or(u64::MAX)
    }

    /// A write to a DAC (the low byte) and its volume (the high one), where `mask` has them.
    fn dac(&mut self, offset: u16, data: u16, mask: u16) {
        let n = usize::from(offset & 7);
        if mask & 0xFF != 0 {
            match offset & 0x60 {
                0x40 => self.asks[0] = false,
                0x60 => self.asks[1] = false,
                _ => {}
            }
            self.active &= !(1 << n);
            self.heard_at(|b| b.dacs[n] = data as u8);
        }
        if mask & 0xFF00 != 0 {
            self.heard_at(|b| b.volumes[n] = (data >> 8) as u8);
        }
    }

    fn counter(&mut self, pit: usize, offset: u16, data: u16) {
        let (now, tick) = (self.now * PARTS, self.tick());
        self.stop = true;
        let register = usize::from(offset & 3);
        if register < 3 {
            self.counters[pit * 3 + register].write(data as u8, now, tick);
        } else if data >> 6 & 3 < 3 && data >> 4 & 3 != 0 {
            let access = (data >> 4 & 3) as u8;
            let mode = match (data >> 1 & 7) as u8 {
                m @ 6..=7 => m - 4,
                m => m,
            };
            self.counters[pit * 3 + usize::from(data >> 6 & 3)] =
                Counter { mode, access, high: access == 2, ..Counter::default() };
        }
    }

    /// One of the board's chips, behind the 80186's peripheral chip selects.
    fn select_read(&mut self, at: u32) -> u16 {
        let offset = (at >> 1 & 0x3F) as u16;
        match (at >> 7, self.kind) {
            (0, Kind::Redline) => u16::from(self.active) << 1 & 0x7E,
            (0, _) => u16::from(self.active) >> 1 & 0x3E,
            (1, _) => self.command,
            (3, Kind::Wsf) => {
                let _ = offset;
                0
            }
            _ => 0xFFFF,
        }
    }

    fn select_write(&mut self, at: u32, data: u16, mask: u16) {
        let offset = (at >> 1 & 0x3F) as u16;
        match (at >> 7, self.kind) {
            (1, _) => self.response = data,
            (2, _) if mask & 0xFF != 0 => self.counter(0, offset, data),
            (3, Kind::Redline | Kind::Leland) if mask & 0xFF != 0 => self.counter(1, offset, data),
            (3, Kind::Wsf) if mask & 0xFF != 0 => {
                self.hear(self.now);
                if let Some(m) = &mut self.music {
                    m.write_port(offset as u8 & 1, data as u8);
                }
            }
            (4, Kind::Redline) if mask & 0xFF != 0 => self.counter(2, offset, data),
            (4, Kind::Leland | Kind::Ataxx | Kind::Wsf) if mask == 0xFFFF => {
                self.active &= !(1 << 6);
                self.heard_at(|b| b.dac9 = data);
            }
            (5, Kind::Ataxx | Kind::Wsf) => self.ataxx(offset, data, mask),
            _ => {}
        }
    }

    fn ataxx(&mut self, offset: u16, data: u16, mask: u16) {
        match offset & 0x1F {
            0 if mask & 0xFF != 0 => self.dac(0x40, data, 0xFF),
            1 if mask & 0xFF != 0 => self.dac(0x61, data, 0xFF),
            2 if mask & 0xFF != 0 => self.dac(2, data, 0xFF),
            3 if mask & 0xFF != 0 => self.heard_at(|b| {
                b.volumes[0] = (data as u8 & 7) << 5;
                b.volumes[1] = (data as u8 >> 3 & 7) << 5;
                b.volumes[2] = data as u8 & 0xC0;
            }),
            4 if self.kind == Kind::Wsf => self.ext_on = true,
            5 if self.kind == Kind::Wsf => self.ext_on = false,
            n @ (6 | 7) if self.kind == Kind::Wsf => {
                let at = &mut self.ext_at[usize::from(n - 6)];
                *at = (*at >> 4 & !u32::from(mask) | u32::from(data & mask)) << 4;
            }
            _ => {}
        }
    }

    /// What lies at `at` in the memory or (`port`) the port space besides memory.
    #[inline]
    fn place(&self, at: u32, port: bool) -> Place {
        let (base, ports) = self.chip.base();
        let base = if port { base & 0xFFFF } else { base };
        if ports == port && at & !0xFF == base {
            return Place::Chip(at as u8);
        }
        match self.chip.peripheral_select() {
            Some((base, ports)) if ports == port => {
                let base = if port { base & 0xFFFF } else { base };
                match at.wrapping_sub(base) {
                    o @ 0..0x300 => Place::Select(o),
                    _ => Place::Other,
                }
            }
            _ => Place::Other,
        }
    }

    fn port_write(&mut self, port: u16, data: u16, mask: u16) {
        if !self.place_write(u32::from(port), true, data, mask) {
            let offset = port >> 1;
            match self.kind {
                Kind::Redline => {
                    let to = offset >> 8 & 7
                        | if offset & 0x2000 != 0 { 0x40 } else { 0 }
                        | if offset & 0x800 != 0 { 0x20 } else { 0 };
                    self.dac(to, data & 0xFF | offset << 8, 0xFFFF);
                }
                Kind::Leland => self.dac(offset, data, mask),
                _ => {}
            }
        }
    }

    fn port_read(&mut self, port: u16) -> u16 {
        self.place_read(u32::from(port), true).unwrap_or(0)
    }

    /// Writes to what is not memory; false when nothing is there.
    #[inline]
    fn place_write(&mut self, at: u32, port: bool, data: u16, mask: u16) -> bool {
        match self.place(at, port) {
            Place::Chip(offset) => {
                // The chip's registers take the whole word from a byte's write.
                self.chip.write(offset, data, self.now);
                self.stop = true;
            }
            Place::Select(offset) => self.select_write(offset, data, mask),
            Place::Other => return false,
        }
        true
    }

    #[inline]
    fn place_read(&mut self, at: u32, port: bool) -> Option<u16> {
        match self.place(at, port) {
            Place::Chip(offset) => {
                self.stop = true;
                Some(self.chip.read(offset, self.now))
            }
            Place::Select(offset) => Some(self.select_read(offset)),
            Place::Other => None,
        }
    }
}

/// What an address reaches besides memory.
#[derive(Clone, Copy)]
enum Place {
    /// The 80186's own registers.
    Chip(u8),
    /// The board's chips, behind the peripheral chip selects.
    Select(u32),
    Other,
}

/// The bus during a run: the board, and the time at which it began.
struct Wires<'a>(&'a mut Board);

impl Bus for Wires<'_> {
    #[inline]
    fn read_u8(&mut self, addr: u32) -> u8 {
        let word = self.read_u16(addr & !1);
        word.to_le_bytes()[(addr & 1) as usize]
    }

    #[inline]
    fn write_u8(&mut self, addr: u32, val: u8) {
        let (data, mask) =
            if addr & 1 == 0 { (u16::from(val), 0xFF) } else { (u16::from(val) << 8, 0xFF00) };
        if !self.0.place_write(addr & !1, false, data, mask) && addr < 0x2_0000 {
            self.0.ram[(addr & 0x3FFF) as usize] = val;
        }
    }

    #[inline]
    fn read_u16(&mut self, addr: u32) -> u16 {
        if let Some(v) = self.0.place_read(addr, false) {
            return v;
        }
        let (memory, at) = if addr < 0x2_0000 {
            (&self.0.ram[..], (addr & 0x3FFE) as usize)
        } else {
            (&self.0.rom[..], (addr & 0xF_FFFE) as usize)
        };
        u16::from_le_bytes([memory[at], memory[at + 1]])
    }

    #[inline]
    fn write_u16(&mut self, addr: u32, val: u16) {
        if !self.0.place_write(addr, false, val, 0xFFFF) && addr < 0x2_0000 {
            let at = (addr & 0x3FFE) as usize;
            [self.0.ram[at], self.0.ram[at + 1]] = val.to_le_bytes();
        }
    }

    #[inline]
    fn fetch_u8(&mut self, addr: u32) -> u8 {
        if addr < 0x2_0000 {
            self.0.ram[(addr & 0x3FFF) as usize]
        } else {
            self.0.rom[(addr & 0xF_FFFF) as usize]
        }
    }

    fn in_u8(&mut self, port: u16) -> u8 {
        self.0.port_read(port & !1).to_le_bytes()[usize::from(port & 1)]
    }

    fn in_u16(&mut self, port: u16) -> u16 {
        self.0.port_read(port)
    }

    fn out_u8(&mut self, port: u16, val: u8) {
        let v = u16::from(val);
        if port & 1 == 0 {
            self.0.port_write(port, v, 0xFF);
        } else {
            self.0.port_write(port & !1, v << 8, 0xFF00);
        }
    }

    fn out_u16(&mut self, port: u16, val: u16) {
        self.0.port_write(port, val, 0xFFFF);
    }

    #[inline]
    fn poll_irq(&mut self) -> Option<u8> {
        self.0.chip.pending()
    }

    fn ack_irq(&mut self, _vec: u8) {
        self.0.chip.acknowledge();
    }

    fn test_pin(&mut self) -> bool {
        self.0.test
    }

    fn stop_run(&self) -> bool {
        self.0.stop
    }

    /// Between two events of a timer nothing but the CPU changes what it reads.
    fn read_is_pure(&self, _addr: u32) -> bool {
        true
    }
}

/// The sound board.
pub struct Sound {
    cpu: I80186,
    board: Board,
    /// The lines of the master CPU's control port.
    control: u8,
    stream: Stream,
}

impl Sound {
    /// The board with the 80186's ROM and that of the fourth DAC.
    #[must_use]
    pub fn new(kind: Kind, rom: Vec<u8>, ext: Vec<u8>) -> Self {
        let mut s = Self {
            cpu: I80186::new(),
            board: Board {
                kind,
                rom,
                ram: vec![0; 0x4000].into_boxed_slice().try_into().expect("16 KiB"),
                chip: Peripherals::new(),
                counters: [Counter::default(); 9],
                asks: [false; 2],
                active: 0,
                command: 0,
                response: 0,
                test: true,
                dacs: [0; 8],
                volumes: [0; 8],
                dac9: 0x200,
                ext,
                ext_at: [0; 2],
                ext_on: false,
                music: (kind == Kind::Wsf).then(|| Box::new(Ym2151::new())),
                music_made: 0,
                music_level: 0.0,
                now: 0,
                stop: false,
                loud: if matches!(kind, Kind::Ataxx | Kind::Wsf) { 32_767.0 } else { 16_384.0 },
                level: 0.0,
                sum: 0.0,
                heard: 0,
                samples: 0,
                rest: 0.0,
                out: Vec::with_capacity(1024),
            },
            control: 0xF8,
            stream: Stream::new(RATE, DEFAULT_SAMPLE_RATE),
        };
        s.restart();
        s
    }

    /// Everything but the ROM as at power on.
    pub fn power_on(&mut self) {
        let (rom, ext) = (std::mem::take(&mut self.board.rom), std::mem::take(&mut self.board.ext));
        *self = Self::new(self.board.kind, rom, ext);
    }

    /// The reset pin's end.
    fn restart(&mut self) {
        self.cpu.reset();
        let b = &mut self.board;
        b.chip.reset();
        b.counters = [Counter::default(); 9];
        b.asks = [false; 2];
        b.active = 0;
        (b.ext_at, b.ext_on) = ([0; 2], false);
        if b.kind == Kind::Wsf {
            b.volumes[3] = 0xFF;
        }
        b.level = b.mix_level();
    }

    /// The master CPU's control lines at clock `now`: reset, `INT0`, `TEST` and `INT1`, all active low
    /// at the latch.
    pub fn set_control(&mut self, data: u8, now: u64) {
        if (self.control ^ data) & 0xF8 == 0 {
            return;
        }
        self.run(now);
        self.board.test = data & 0x10 == 0;
        self.board.chip.set_int(0, data & 0x20 != 0);
        self.board.chip.set_int(1, data & 0x08 != 0);
        let released = data & !self.control & 0x80 != 0;
        self.control = data;
        if released {
            self.restart();
        }
    }

    /// Half of the command word at clock `now`.
    pub fn set_command(&mut self, high: bool, data: u8, now: u64) {
        self.run(now);
        let shift = if high { 8 } else { 0 };
        self.board.command = self.board.command & !(0xFF << shift) | u16::from(data) << shift;
    }

    /// What the 80186 answered by clock `now`.
    pub fn response(&mut self, now: u64) -> u8 {
        self.run(now);
        self.board.response as u8
    }

    /// Runs the 80186 to clock `until`.
    pub fn run(&mut self, until: u64) {
        while self.cpu.cycles() < until {
            let now = self.cpu.cycles();
            if self.control & 0x80 == 0 {
                self.cpu.set_cycles(until);
                break;
            }
            self.board.now = now;
            self.board.advance();
            if let Some(n) = (0..2).find(|&n| self.board.chip.wants(n, self.board.asks[n])) {
                self.transfer(n);
                continue;
            }
            let next = self.board.next().clamp(now + 1, until);
            self.board.stop = false;
            self.step_to(next);
        }
        self.board.now = self.cpu.cycles();
    }

    /// Runs the CPU to `next`, or until it did something that moves the timers.
    fn step_to(&mut self, next: u64) {
        let mut bus = Wires(&mut self.board);
        super::trace::run_8086("custom:audiocpu", &mut self.cpu, &mut bus, next);
    }

    fn transfer(&mut self, n: usize) {
        let t = self.board.chip.transfer(n);
        let mut bus = Wires(&mut self.board);
        let (from, to) = (t.source, t.target);
        if t.word {
            let v = if from.1 { bus.in_u16(from.0 as u16) } else { bus.read_u16(from.0) };
            if to.1 { bus.out_u16(to.0 as u16, v) } else { bus.write_u16(to.0, v) }
        } else {
            let v = if from.1 { bus.in_u8(from.0 as u16) } else { bus.read_u8(from.0) };
            if to.1 { bus.out_u8(to.0 as u16, v) } else { bus.write_u8(to.0, v) }
        }
        self.cpu.idle(8);
    }

    /// Mixes the sound up to clock `end`.
    pub fn mix(&mut self, end: u64, mixer: &mut AudioMixer) {
        self.board.hear(end);
        self.stream.push(self.board.out.drain(..));
        mixer.mix_stream(&mut self.stream, 1 << 16);
    }
}

impl Stateful for Sound {
    fn state(&mut self, io: &mut StateIo) {
        self.cpu.state(io);
        self.control.state(io);
        self.stream.state(io);
        let b = &mut self.board;
        b.ram.state(io);
        b.chip.state(io);
        b.counters.state(io);
        b.asks.state(io);
        b.active.state(io);
        b.command.state(io);
        b.response.state(io);
        b.test.state(io);
        b.dacs.state(io);
        b.volumes.state(io);
        b.dac9.state(io);
        b.ext_at.state(io);
        b.ext_on.state(io);
        if let Some(m) = &mut b.music {
            m.state(io);
        }
        b.music_made.state(io);
        b.now.state(io);
        b.heard.state(io);
        b.samples.state(io);
        b.out.state(io);
        for f in [&mut b.music_level, &mut b.sum, &mut b.rest] {
            let mut bits = f.to_bits();
            bits.state(io);
            *f = f32::from_bits(bits);
        }
        if io.loading() {
            b.level = b.mix_level();
        }
    }
}
