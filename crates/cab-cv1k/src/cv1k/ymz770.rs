//! Yamaha YMZ770C-F (AMMS-A): eight channels of compressed sound and eight sequencers that
//! play lists of register writes from the sound ROM.
//!
//! Follows MAME 0.289 `src/devices/sound/ymz770.cpp` and `ymz770.h` (Olivier Galibert, R. Belmont
//! and MetalliC, BSD-3-Clause): Yamaha published no manual that describes the chip's data. Of its
//! two outputs the CV1000 connects the right one only.

use forge_state::{StateIo, Stateful};

use super::amm::{BLOCK, Decoder};

/// Samples a second until a block names another rate: the 16.384 MHz clock over 1,024.
const RATE: u32 = 16_000;

#[derive(Clone)]
struct Channel {
    phrase: u8,
    /// Volume and pan that the program set, taken over at the next block.
    set: [u8; 2],
    /// Volume and pan in use.
    used: [u8; 2],
    /// Whether the volume was ever set (the other volume stage is then fully open).
    open: bool,
    looped: bool,
    pending: bool,
    playing: bool,
    last_block: bool,
    decoder: Decoder,
    out: Box<[i16; BLOCK]>,
    left: usize,
    at: usize,
    table: u8,
    /// The next block's first bit.
    pos: usize,
}

impl Channel {
    fn new() -> Self {
        Self {
            phrase: 0,
            set: [0, 64],
            used: [0, 64],
            open: false,
            looped: false,
            pending: false,
            playing: false,
            last_block: false,
            decoder: Decoder::new(),
            out: Box::new([0; BLOCK]),
            left: 0,
            at: 0,
            table: 0,
            pos: 0,
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
struct Sequence {
    number: u8,
    timer: u16,
    /// Channels it stops when it ends.
    stops: u8,
    looped: bool,
    playing: bool,
    /// Where it reads.
    at: u32,
    /// Samples until it reads on.
    wait: u32,
}

/// The sound chip.
pub struct Ymz770 {
    rom: Vec<u8>,
    reg: u8,
    mute: bool,
    volume: u8,
    boost: u8,
    limit: u8,
    channels: [Channel; 8],
    sequences: [Sequence; 8],
    rate: u32,
    /// The CPU cycle that sound is made up to, and the part of a sample left there.
    cycle: u64,
    part: u64,
    /// Samples made since the board took them.
    pub samples: Vec<i16>,
}

impl Ymz770 {
    /// The chip at power-on with its sound ROM.
    pub fn new(rom: Vec<u8>) -> Self {
        Self {
            rom,
            reg: 0,
            mute: false,
            volume: 0,
            boost: 0,
            limit: 0,
            channels: std::array::from_fn(|_| Channel::new()),
            sequences: [Sequence::default(); 8],
            rate: RATE,
            cycle: 0,
            part: 0,
            samples: Vec::with_capacity(1024),
        }
    }

    /// As at power-on, at CPU cycle 0.
    pub fn reset(&mut self) {
        let rom = std::mem::take(&mut self.rom);
        *self = Self::new(rom);
    }

    fn byte(&self, at: u32) -> u8 {
        self.rom.get(at as usize % self.rom.len().max(1)).copied().unwrap_or(0)
    }

    /// The address in entry `n` of a table of phrases (at 0) or sequences (at 0x400).
    fn entry(&self, table: u32, n: u8) -> u32 {
        let at = table + u32::from(n) * 4;
        u32::from(self.byte(at + 1)) << 16
            | u32::from(self.byte(at + 2)) << 8
            | u32::from(self.byte(at + 3))
    }

    /// Makes sound up to CPU cycle `at` of a `clock` Hz CPU.
    pub fn run(&mut self, at: u64, clock: u64) {
        while self.cycle < at {
            // A block may change the rate: sound is made in parts no longer than a millisecond.
            let to = at.min(self.cycle + clock / 1000);
            self.part += (to - self.cycle) * u64::from(self.rate);
            self.cycle = to;
            let n = self.part / clock;
            self.part %= clock;
            for _ in 0..n {
                let s = self.sample();
                self.samples.push(s);
            }
        }
    }

    /// A write to the address (`offset` even) or data register.
    pub fn write(&mut self, offset: u32, val: u8) {
        if offset & 1 == 0 {
            self.reg = val;
        } else {
            self.set(self.reg, val);
        }
    }

    fn set(&mut self, reg: u8, val: u8) {
        match reg {
            0x00 => self.mute = val & 1 != 0,
            0x01 => self.volume = val,
            0x02 => {
                self.boost = val & 7;
                self.limit = val >> 4 & 7;
            }
            0x40..=0x5F => {
                let ch = &mut self.channels[usize::from(reg >> 2 & 7)];
                match reg & 3 {
                    0 => ch.phrase = val,
                    1 => {
                        ch.open = true;
                        ch.set[0] = val;
                    }
                    2 => ch.set[1] = val << 3,
                    _ => {
                        // 2 starts, 6 starts unless it plays, 0 stops.
                        match val & 6 {
                            2 => ch.start(),
                            6 if !ch.playing => ch.start(),
                            0 => ch.playing = false,
                            _ => {}
                        }
                        ch.looped = val & 1 != 0;
                    }
                }
            }
            0x80.. => {
                let n = usize::from(reg >> 4 & 7);
                let first = self.entry(0x400, self.sequences[n].number);
                let sq = &mut self.sequences[n];
                match reg & 15 {
                    0 => sq.number = val,
                    1 => {
                        if val & 6 == 2 || val & 6 == 6 && !sq.playing {
                            sq.at = first;
                            sq.wait = 0;
                            sq.playing = true;
                        } else if val & 6 == 0 && sq.playing {
                            sq.playing = false;
                            stop(&mut self.channels, sq.stops);
                        }
                        sq.looped = val & 1 != 0;
                    }
                    2 => sq.timer = sq.timer & 0xFF | u16::from(val) << 8,
                    3 => sq.timer = sq.timer & 0xFF00 | u16::from(val),
                    6 => sq.stops = val,
                    _ => {}
                }
            }
            _ => {}
        }
    }

    /// Lets each sequencer read one entry of its list, if it does not wait.
    fn sequence(&mut self) {
        for n in 0..8 {
            let sq = self.sequences[n];
            if !sq.playing {
                continue;
            }
            if sq.wait > 0 {
                self.sequences[n].wait -= 1;
                continue;
            }
            let (reg, val) = (self.byte(sq.at), self.byte(sq.at.wrapping_add(1)));
            self.sequences[n].at = sq.at.wrapping_add(2);
            match reg {
                0x0F => {
                    stop(&mut self.channels, sq.stops);
                    if sq.looped {
                        self.sequences[n].at = self.entry(0x400, sq.number);
                    } else {
                        self.sequences[n].playing = false;
                    }
                }
                0x0E => self.sequences[n].wait = u32::from(sq.timer) * 32 + 31,
                _ => self.set(reg, val),
            }
        }
    }

    /// Decodes the next block of channel `n`, or ends it.
    #[cold]
    fn next_block(&mut self, n: usize) {
        loop {
            let ch = &mut self.channels[n];
            if ch.last_block {
                if ch.looped {
                    ch.pending = true;
                } else {
                    ch.playing = false;
                    ch.decoder.clear();
                    return;
                }
            }
            if ch.pending {
                let phrase = ch.phrase;
                let at = self.entry(0, phrase);
                let table = self.byte(u32::from(phrase) * 4) >> 4 & 7;
                let ch = &mut self.channels[n];
                (ch.table, ch.pos) = (table, at as usize * 8);
                if !ch.last_block && ch.set[0] != ch.used[0] {
                    ch.decoder.clear();
                }
                ch.pending = false;
            }
            let ch = &mut self.channels[n];
            let info = ch.decoder.decode(&self.rom, ch.pos, usize::from(ch.table), &mut ch.out);
            match info {
                Some(info) if info.samples > 0 => {
                    ch.pos = info.end;
                    ch.left = info.samples;
                    ch.at = 0;
                    ch.last_block = info.samples < BLOCK;
                    ch.used = ch.set;
                    self.rate = info.rate;
                    return;
                }
                _ => {
                    if let Some(info) = info {
                        ch.pos = info.end;
                    }
                    // A phrase without any sound would be tried for ever.
                    ch.playing = !ch.last_block;
                    ch.last_block = true;
                    if !ch.playing {
                        ch.decoder.clear();
                        return;
                    }
                }
            }
        }
    }

    /// One sample of the right output.
    fn sample(&mut self) -> i16 {
        self.sequence();
        let mut mix = 0i32;
        for n in 0..8 {
            if self.channels[n].left == 0 {
                if !self.channels[n].playing {
                    continue;
                }
                self.next_block(n);
            }
            let ch = &mut self.channels[n];
            if ch.left == 0 {
                continue;
            }
            let s = i32::from(ch.out[ch.at]);
            let s = if ch.open { s } else { 0 };
            ch.at += 1;
            ch.left -= 1;
            mix += (((s * i32::from(ch.used[0])) >> 7) * i32::from(ch.used[1])) >> 7;
            if ch.left == 0 && !ch.playing {
                ch.decoder.clear();
            }
        }
        if self.mute {
            return 0;
        }
        let mix = (mix * i32::from(self.volume)) >> (7 - self.boost);
        let most = match self.limit {
            3 => 32768 * 75 / 100,
            2 => 32768 * 875 / 1000,
            _ => 32768,
        };
        mix.clamp(-most, most.min(32767)) as i16
    }
}

impl Channel {
    fn start(&mut self) {
        self.pending = true;
        self.playing = true;
        self.last_block = false;
    }
}

/// Stops the channels in `mask`.
fn stop(channels: &mut [Channel; 8], mask: u8) {
    for (n, ch) in channels.iter_mut().enumerate() {
        if mask & 1 << n != 0 {
            ch.playing = false;
        }
    }
}

impl Stateful for Ymz770 {
    fn state(&mut self, io: &mut StateIo) {
        self.reg.state(io);
        self.mute.state(io);
        self.volume.state(io);
        self.boost.state(io);
        self.limit.state(io);
        self.rate.state(io);
        self.cycle.state(io);
        self.part.state(io);
        for ch in &mut self.channels {
            ch.phrase.state(io);
            ch.set.state(io);
            ch.used.state(io);
            ch.open.state(io);
            ch.looped.state(io);
            ch.pending.state(io);
            ch.playing.state(io);
            ch.last_block.state(io);
            ch.left.state(io);
            ch.at.state(io);
            ch.table.state(io);
            ch.pos.state(io);
            ch.out.state(io);
            let (history, pos) = ch.decoder.parts();
            for v in history.iter_mut() {
                let mut bits = v.to_bits();
                bits.state(io);
                *v = f64::from_bits(bits);
            }
            pos.state(io);
            if io.loading()
                && (ch.at + ch.left > BLOCK || *pos > 16 * 32 || !pos.is_multiple_of(32))
            {
                io.fail("YMZ770 state out of range");
                return;
            }
        }
        for sq in &mut self.sequences {
            sq.number.state(io);
            sq.timer.state(io);
            sq.stops.state(io);
            sq.looped.state(io);
            sq.playing.state(io);
            sq.at.state(io);
            sq.wait.state(io);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_sequence_writes_registers_waits_and_ends() {
        let mut rom = vec![0xFFu8; 0x1000];
        rom[0x400..0x404].copy_from_slice(&[0, 0, 0x08, 0x00]);
        rom[0x800..0x80A].copy_from_slice(&[0x01, 0x40, 0x0E, 0, 0x01, 0x80, 0x0F, 0, 0, 0]);
        let mut y = Ymz770::new(rom);
        y.write(0, 0x80);
        y.write(1, 0);
        y.write(0, 0x81);
        y.write(1, 2);
        y.sample();
        assert_eq!(y.volume, 0x40);
        for _ in 0..32 {
            y.sample();
            assert_eq!(y.volume, 0x40);
        }
        y.sample();
        assert_eq!(y.volume, 0x80);
        assert!(y.sequences[0].playing);
        y.sample();
        assert!(!y.sequences[0].playing);
    }

    #[test]
    fn a_phrase_that_holds_no_sound_ends() {
        let mut y = Ymz770::new(vec![0; 0x1000]);
        for (r, v) in [(0x40, 1), (0x41, 0x80), (0x43, 3)] {
            y.write(0, r);
            y.write(1, v);
        }
        y.sample();
        assert!(!y.channels[0].playing);
    }

    #[test]
    fn sixteen_thousand_samples_are_made_in_a_second() {
        let mut y = Ymz770::new(vec![0; 0x1000]);
        for f in 1..=60 {
            y.run(f * 1_000_003 / 60, 1_000_003);
        }
        assert_eq!(y.samples.len(), 16_000);
    }
}
