//! Taito's board for Slap Shot and Operation Wolf 3: a 68000 with the F2 System's sprites in 64 colours, a
//! TC0480SCP, a TC0360PRI and a battery clock whose RAM holds the settings.
//!
//! A port of MAME 0.289's `src/mame/taito/slapshot.cpp` and `slapshot_v.cpp` (BSD-3-Clause,
//! David Graves), and of the timing of `src/devices/machine/adc0808.cpp` (BSD-3-Clause, Dirk
//! Best).

use cab_board::m68k::{self, Irqs};
use cab_gaelco::gaelco::common::{FrameClock, byte_lane, byte_of, merge, rom_words};
use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use cab_taito::taito::chips::{
    TaitoSoundChip, TaitoZ80Sound, Tc0360Pri, Tc0480Scp, decode_16x16_4bpp_packed_lsb,
    decode_16x16_6bpp_f2,
};
use forge_m68000::{Bus, Cpu};
use forge_state::{StateIo, Stateful};

use super::kit::{low_bits, rams};
use super::taito_picture::{Picture, Piece, WIDTH, hidden_by};
use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput, VideoFrame};

/// The driver's name.
pub const DRIVER_ID: &str = "slapshot";

/// The 68000's and the Z80's clock in Hz.
const CLOCK: u64 = 16_000_000;
const SOUND_CLOCK: u64 = 4_000_000;
const HEIGHT: usize = 224;
/// Cycles from the interrupt at vertical blank to the second one.
const SECOND: u64 = 199_500;
/// The watchdog resets the board after three seconds without a sign of life, in MAME's reckoning.
const PATIENCE: u64 = 3 * CLOCK;
/// Operation Wolf 3 writes its settings into a blank battery RAM, and runs only from the next time it is
/// switched on: so many frames after the first time that is done for the player.
const FIRST_BOOT: u16 = 400;
/// Where the settings keep both guns' positions at the test mode's crosses, across and down at the top right
/// and then at the bottom left, and those that put a shot where the gun aims here. In a blank RAM they are
/// all 0, and every shot goes to a corner.
const GUN_RANGE: usize = 6;
const CROSSES: [u8; 8] = [0x30, 0x48, 0x30, 0x48, 0xCA, 0xB2, 0xCA, 0xB2];
/// Cycles of a conversion: 66 clocks at 500 kHz.
const CONVERSION: u64 = 66 * CLOCK / 500_000;

/// What the sprite list last said: whether sprites are off, in which half the list goes on, and the
/// scroll of them all.
#[derive(Clone, Copy, Debug, Default)]
struct List {
    off: bool,
    flip: bool,
    half: bool,
    scroll: (i16, i16),
}

/// The board behind the 68000's bus.
struct Board {
    rom: Vec<u16>,
    ram: Vec<u16>,
    sprites: Vec<u16>,
    /// The upper bits of the sprites' tiles.
    extra: Vec<u16>,
    palette: Vec<u16>,
    colours: Vec<[u8; 4]>,
    /// The battery clock's 8 KiB. The clock itself stands still.
    nvram: Vec<u8>,
    layers: Tc0480Scp,
    order: Tc0360Pri,
    sound: TaitoZ80Sound,
    clock: u64,
    irqs: Irqs,
    coins: u8,
    buttons: u8,
    system: u8,
    sticks: u8,
    test: bool,
    coin_control: u8,
    /// Each player's gun across and down, and the converter's result.
    guns: [u8; 4],
    converted: u8,
    /// The cycle of the last sign of life.
    alive: u64,
}

/// A sign-extended 12-bit number.
const fn signed(v: u16) -> i32 {
    ((v << 4) as i16 >> 4) as i32
}

impl Board {
    fn sync(&mut self, at: u64) {
        self.sound
            .run_until((u128::from(at) * u128::from(SOUND_CLOCK) / u128::from(self.clock)) as u64);
    }

    fn controls(&self, reg: u32) -> u8 {
        match reg & 7 {
            1 => self.coins,
            2 => self.buttons,
            3 => self.system,
            4 => self.coin_control,
            7 => self.sticks,
            0 => 0,
            _ => 0xFF,
        }
    }

    #[inline(always)]
    fn read(&mut self, addr: u32, at: u64) -> u16 {
        let addr = addr & 0xFF_FFFE;
        if let Some(&w) = self.rom.get(addr as usize >> 1) {
            return w;
        }
        match self.ram.get((addr as usize).wrapping_sub(0x50_0000) >> 1) {
            Some(&w) => w,
            None => self.read_parts(addr, at),
        }
    }

    #[inline(never)]
    fn read_parts(&mut self, addr: u32, at: u64) -> u16 {
        let word = addr as usize >> 1;
        match addr >> 12 {
            0x600..=0x60F => self.sprites[word & 0x7FFF],
            0x700 | 0x701 => self.extra[word & 0xFFF],
            0x800..=0x80F => self.layers.ram_r(word & 0x7FFF),
            0x830 => self.layers.ctrl_r(word & 0x7FF),
            0x900..=0x907 => self.palette[word & 0x3FFF],
            0xA00..=0xA03 => u16::from(self.nvram[word & 0x1FFF]) << 8 | 0xFF,
            0xC00 if addr & 0xFFF < 0x10 => u16::from(self.controls(word as u32)) << 8,
            0xC00 if addr & 0xFF0 == 0x20 => {
                let mut value = self.controls(word as u32);
                // The service switch takes the place of the first start button here.
                if word & 7 == 3 {
                    value = value & 0xEF | if self.test { 0 } else { 0x10 };
                }
                u16::from(value) << 8
            }
            0xD00 if addr & 0xFFF == 2 => {
                self.sync(at);
                u16::from(self.sound.syt.master_comm_r()) << 8
            }
            0xE00 if addr & 0xFFF < 0x10 => {
                self.irqs.clear(3);
                u16::from(self.converted) << 8
            }
            _ => 0xFFFF,
        }
    }

    #[inline(always)]
    fn write(&mut self, addr: u32, val: u16, mask: u16, at: u64) {
        let addr = addr & 0xFF_FFFE;
        match self.ram.get_mut((addr as usize).wrapping_sub(0x50_0000) >> 1) {
            Some(w) => merge(w, val, mask),
            None => self.write_parts(addr, val, mask, at),
        }
    }

    #[inline(never)]
    fn write_parts(&mut self, addr: u32, val: u16, mask: u16, at: u64) {
        let word = addr as usize >> 1;
        let high = (val >> 8) as u8;
        match addr >> 12 {
            0x600..=0x60F => merge(&mut self.sprites[word & 0x7FFF], val, mask),
            0x700 | 0x701 => merge(&mut self.extra[word & 0xFFF], val, mask),
            0x800..=0x80F => self.layers.ram_w(word & 0x7FFF, val, mask),
            0x830 => self.layers.ctrl_w(word & 0x7FF, val, mask),
            0x900..=0x907 => {
                let place = word & 0x3FFF;
                merge(&mut self.palette[place], val, mask);
                self.colours[place / 2] = colour(&self.palette[place & !1..]);
            }
            // The controls' chip takes either half of a word.
            0xC00 if addr & 0xFFF == 0 => self.alive = at,
            0xC00 if addr & 0xFFF == 8 => {
                self.coin_control = if mask & 0xFF00 == 0 { val as u8 } else { high };
            }
            _ if mask & 0xFF00 == 0 => {}
            0xA00..=0xA03 => self.nvram[word & 0x1FFF] = high,
            0xB00 if addr & 0xFFF < 0x20 => self.order.write(word & 15, high),
            0xD00 => {
                self.sync(at);
                if addr & 2 == 0 {
                    self.sound.syt.master_port_w(high);
                } else if self.sound.syt.master_comm_w(high) {
                    self.sound.pulse_z80_reset();
                }
            }
            0xE00 if addr & 0xFFF < 0x10 => {
                self.converted = self.guns.get(word & 7).copied().unwrap_or(0xFF);
                self.irqs.clear(3);
                self.irqs.raise(3, at + CONVERSION * self.clock / CLOCK);
            }
            _ => {}
        }
    }
}

/// The colour of two palette words: red in the low byte of the first, green and blue in the second.
fn colour(words: &[u16]) -> [u8; 4] {
    let [green, blue] = words[1].to_be_bytes();
    [words[0] as u8, green, blue, 255]
}

impl Bus for Board {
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

    /// The converter holds its line until its result is read.
    fn acknowledge_interrupt(&mut self, level: u8, _at: u64) -> Option<u8> {
        if level != 3 {
            self.irqs.clear(level);
        }
        None
    }

    #[inline(always)]
    fn write_may_affect_ipl(&self, addr: u32) -> bool {
        addr & 0xFF_0000 == 0xE0_0000
    }

    #[inline(always)]
    fn read_is_pure(&self, addr: u32) -> bool {
        let addr = addr & 0xFF_FFFF;
        addr < 0x20_0000 || addr.wrapping_sub(0x50_0000) < 0x1_0000
    }
}

/// The board.
struct SlapshotDriver {
    desc: &'static RomSetDesc,
    cpu: Cpu,
    board: Board,
    /// The sprites as the last picture had them.
    shown: Vec<u16>,
    list: List,
    /// Frames until the board is switched off and on again, 0 if it is not.
    first_boot: u16,
    tiles: Vec<u8>,
    pieces: Vec<Piece>,
    clock: FrameClock,
    picture: Picture,
    fb: Framebuffer,
    mixer: AudioMixer,
}

impl SlapshotDriver {
    /// An entry that steers the list: switches sprites off or on, turns the screen over, and chooses the half
    /// where the next entries are.
    fn steer(list: &mut List, command: u16) {
        list.off = command & 0x1000 != 0;
        list.flip = command & 0x2000 != 0;
        list.half = command & 1 != 0;
    }

    /// The half where the list starts. A game that uses only one half leaves the other one empty.
    fn settle(&self, list: &mut List) {
        list.half &= self.shown[0x4003] != 0 || self.shown[0x4005] != 0;
    }

    /// At vertical blank the list that was shown tells where the next one goes on.
    fn follow_list(&mut self) {
        let mut list = self.list;
        self.settle(&mut list);
        for n in 0..0x400 {
            let place = n * 8 + if list.half { 0x4000 } else { 0 };
            let e = &self.shown[place..place + 8];
            if e[3] & 0x8000 != 0 {
                Self::steer(&mut list, e[5]);
            } else if e[2] & 0xF000 == 0xA000 {
                list.scroll = (signed(e[2]) as i16, signed(e[3]) as i16);
            }
        }
        self.list = list;
    }

    /// Reads the sprite list into [`Self::pieces`]. A big sprite is a run of entries, each a tile that stands
    /// next to the one before.
    fn read_list(&mut self, hidden: [u16; 4]) {
        let mut list = self.list;
        self.settle(&mut list);
        self.pieces.clear();
        let mut more_scroll = (0, 0);
        let (mut scroll_x, mut scroll_y) = (0, 0);
        let (mut x, mut y) = (0, 0);
        let (mut first_x, mut first_y) = (0, 0);
        let mut colour = 0;
        // Of the big sprite: its corner, how much it is shrunk, and the tile's column and row.
        let mut big: Option<([i32; 2], [i32; 2])> = None;
        let (mut column, mut line) = (0, 0);
        for n in 0..0x400 {
            let place = n * 8 + if list.half { 0x4000 } else { 0 };
            let e = &self.shown[place..place + 8];
            if e[3] & 0x8000 != 0 {
                Self::steer(&mut list, e[5]);
                continue;
            }
            match e[2] >> 12 {
                0xA => list.scroll = (signed(e[2]) as i16, signed(e[3]) as i16),
                0x5 => more_scroll = (signed(e[2]), signed(e[3])),
                _ => {}
            }
            if list.off {
                continue;
            }
            let how = e[4] >> 8;
            let shrink = [i32::from(e[1] & 0xFF), i32::from(e[1] >> 8)];
            let goes_on = how & 8 != 0;
            if goes_on && big.is_none() {
                big = Some(([i32::from(e[2] & 0xFFF), i32::from(e[3] & 0xFFF)], shrink));
                (column, line) = (0, 0);
            }
            if how & 4 == 0 {
                colour = e[4] & 0xFF;
            }
            if big.is_none() || how & 0xF0 == 0 {
                // The left 96 columns are off the screen, and 3 more.
                let edge = 0x60 + if list.flip { -3 } else { 3 };
                let all = (i32::from(list.scroll.0), i32::from(list.scroll.1));
                (scroll_x, scroll_y) = match e[2] >> 14 {
                    2 | 3 => (-edge, 0),
                    1 => (all.0 - edge, all.1),
                    _ => (more_scroll.0 + all.0 - edge, more_scroll.1 + all.1),
                };
                (x, y) = (i32::from(e[2] & 0xFFF), i32::from(e[3] & 0xFFF));
                (first_x, first_y) = (x, y);
            } else {
                if how & 0x10 == 0 {
                    y = first_y;
                } else if how & 0x20 != 0 {
                    y += 16;
                    line += 1;
                }
                if how & 0x40 == 0 {
                    x = first_x;
                } else if how & 0x80 != 0 {
                    x += 16;
                    line = 0;
                    column += 1;
                }
            }
            let size = if let Some((corner, shrink)) = big {
                if shrink == [0, 0] {
                    (16, 16)
                } else {
                    let at = |from: i32, n: i32, less: i32| from + n * (0x100 - less) / 16;
                    (x, y) = (at(corner[0], column, shrink[0]), at(corner[1], line, shrink[1]));
                    let next =
                        (at(corner[0], column + 1, shrink[0]), at(corner[1], line + 1, shrink[1]));
                    (next.0 - x, next.1 - y)
                }
            } else {
                ((0x100 - shrink[0]) / 16, (0x100 - shrink[1]) / 16)
            };
            if !goes_on {
                big = None;
            }
            // The second half's upper 16 KiB of entries share the first one's tile bits.
            let bits = if place >= 0x4000 { place - 0x2000 } else { place } >> 3;
            let code = usize::from(e[0] & 0xFF | self.board.extra[bits] & 0xFF00);
            if code == 0 {
                continue;
            }
            let mut flip = (how & 1 != 0, how & 2 != 0);
            let mut at = (signed((x + scroll_x) as u16), signed((y + scroll_y) as u16));
            if list.flip {
                at = (319 - at.0 - size.0, 256 - at.1 - size.1);
                flip = (!flip.0, !flip.1);
            }
            self.pieces.push(Piece {
                code,
                pens: colour >> 2 << 6,
                flip,
                place: at,
                size,
                hidden: hidden[usize::from(colour >> 6)],
            });
        }
    }

    fn render(&mut self) {
        let r = |n: usize| {
            let v = self.board.order.read(n);
            [v & 15, v >> 4]
        };
        let ([a, b], [c, d]) = (r(4), r(5));
        let layers = [a, b, c, d];
        let ([a, b], [c, d]) = (r(6), r(7));
        let sprites = [a, b, c, d];
        let order = self.board.layers.layer_order();
        let hidden = sprites.map(|s| hidden_by(s, order.map(|layer| layers[layer])));
        self.read_list(hidden);

        self.picture.clear();
        for (n, &layer) in order.iter().enumerate() {
            self.picture.layer(&self.board.layers, layer, false, 1 << n);
        }
        self.picture.sprites(&self.tiles, &self.pieces);
        self.picture.layer(&self.board.layers, 4, false, 0);
        self.picture.show(&self.board.colours, &mut self.fb);
    }
}

impl SlapshotDriver {
    /// The reset line, which the watchdog pulls too: RAM keeps what it holds.
    fn reset_line(&mut self) {
        let b = &mut self.board;
        b.sound.pulse_z80_reset();
        b.sound.syt.reset();
        b.irqs = Irqs::default();
        (b.coin_control, b.converted) = (0, 0);
        b.alive = self.cpu.cycles();
        m68k::reset(&mut self.cpu, b);
    }
}

impl ArcadeDriver for SlapshotDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "Taito Slap Shot (MC68000 @ 16 MHz + TC0480SCP + Z80 + YM2610B)".to_string()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        const STICK: [(u16, u16); 4] =
            [(ArcadePad::UP, 1), (ArcadePad::DOWN, 2), (ArcadePad::LEFT, 4), (ArcadePad::RIGHT, 8)];
        const BUTTONS: [(u16, u16); 3] =
            [(ArcadePad::BTN1, 1), (ArcadePad::BTN2, 2), (ArcadePad::BTN3, 4)];
        if self.first_boot > 0 {
            self.first_boot -= 1;
            if self.first_boot == 0 {
                self.board.nvram[GUN_RANGE..][..8].copy_from_slice(&CROSSES);
                self.reset();
            }
        }
        let b = &mut self.board;
        let [p1, p2] = [input.pads[0], input.pads[1]];
        let both =
            |keys: &[(u16, u16)]| (low_bits(p1, keys) & 0x0F | low_bits(p2, keys) << 4) as u8;
        b.coins = low_bits(p1, &[(ArcadePad::COIN, 0x10)]) as u8;
        b.system = low_bits(p1, &[(ArcadePad::SERVICE, 1), (ArcadePad::START, 0x10)]) as u8
            & low_bits(p2, &[(ArcadePad::START, 0x20)]) as u8;
        if self.desc.uses_pointer {
            b.coins &= low_bits(p2, &[(ArcadePad::COIN, 0x20)]) as u8;
            b.system |= 0x30;
            b.sticks = 0xFF;
            // The trigger, a grenade, and the start button, which is the third button too.
            b.buttons = 0xFF;
            for (n, (gun, pad)) in input.guns.iter().zip([p1, p2]).enumerate() {
                let start = pad.has(ArcadePad::START);
                let held = u8::from(gun.fire) | u8::from(gun.second) << 1 | u8::from(start) << 2;
                b.buttons &= !(held << (n * 4));
                // The program counts a step of the converter as two pixels.
                b.guns[n * 2] = gun.scale_x(0x80 + 80, 0x80 - 80) as u8;
                b.guns[n * 2 + 1] = gun.scale_y(0x80 - 56, 0x80 + 56) as u8;
            }
        } else {
            b.buttons = both(&BUTTONS);
            b.sticks = both(&STICK);
        }
        b.test = input.service_active || p1.has(ArcadePad::TEST);
        b.sound.begin_frame(render_audio);

        // A frame starts at vertical blank.
        let (start, end) = self.clock.bounds(self.cpu.cycles());
        if let Some(start) = start {
            self.board.irqs.raise_on(&mut self.cpu, 5, FrameClock::irq_at(start));
            let second = start + SECOND * self.board.clock / CLOCK;
            self.board.irqs.raise(6, FrameClock::irq_at(second));
            self.follow_list();
        }
        while self.cpu.cycles() < end {
            let due = self.board.alive + PATIENCE;
            crate::trace::run_m68k(&mut self.cpu, &mut self.board, end.min(due), |_| true);
            if self.cpu.cycles() >= self.board.alive + PATIENCE {
                self.reset_line();
            }
        }
        self.shown.copy_from_slice(&self.board.sprites);

        self.board.sync(end);
        self.mixer.begin_frame(self.clock.out_samples());
        if render_audio {
            self.mixer.mix_resampled_stereo(&self.board.sound.stereo_buf, 256);
        }
        let _ = self.mixer.finish_frame(false);
        if render_video {
            self.render();
        }
    }

    fn light_guns(&self) -> usize {
        if self.desc.uses_pointer { 2 } else { 0 }
    }

    fn reset(&mut self) {
        let b = &mut self.board;
        for ram in [&mut b.ram, &mut b.sprites, &mut b.extra, &mut b.palette, &mut self.shown] {
            ram.fill(0);
        }
        b.colours.fill([0, 0, 0, 255]);
        b.layers.reset();
        b.order.reset();
        b.sound.reset();
        self.list = List { off: true, ..List::default() };
        self.reset_line();
        self.clock.reset();
        self.mixer.reset();
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: WIDTH as u32, height: HEIGHT as u32, rgba: self.fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.clock.set_speed(config.cpu_speed_percent);
        self.board.clock = self.clock.now();
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"SLAP", 1, |io, _| {
            self.cpu.state(io);
            let b = &mut self.board;
            let words =
                &mut [&mut b.ram, &mut b.sprites, &mut b.extra, &mut b.palette, &mut self.shown];
            if !rams(io, words) {
                return;
            }
            io.bytes(&mut b.nvram);
            b.layers.state(io);
            b.order.state(io);
            b.sound.state(io);
            b.irqs.held.state(io);
            b.irqs.at.state(io);
            b.coin_control.state(io);
            b.converted.state(io);
            b.alive.state(io);
            let l = &mut self.list;
            l.off.state(io);
            l.flip.state(io);
            l.half.state(io);
            l.scroll.0.state(io);
            l.scroll.1.state(io);
            self.first_boot.state(io);
            self.clock.state(io);
            if io.loading() {
                for (to, words) in b.colours.iter_mut().zip(b.palette.as_chunks::<2>().0) {
                    *to = colour(words);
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
            self.first_boot = 0;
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
    let region = |name: &str| rom_set.require_region(name);
    let mut layers = Tc0480Scp::new(decode_16x16_4bpp_packed_lsb(region("tc0480scp")?));
    (layers.x_offset, layers.y_offset, layers.text_xoffs, layers.text_yoffs) = (33, 9, -1, -1);
    // The layers' colours begin behind the sprites' 4,096 pens.
    layers.col_base = 4096 / 16;
    let mut sound = TaitoZ80Sound::new(
        TaitoSoundChip::Ym2610,
        SOUND_CLOCK,
        8_000_000,
        region("audiocpu")?.to_vec(),
        region("ymsnd:adpcma")?.to_vec(),
        Vec::new(),
        Vec::new(),
        false,
        false,
        true,
    );
    // ADPCM-A against the rest as MAME 0.289 has it.
    sound.ym2610.set_adpcm_a_level(489);
    let mut nvram = vec![0xFF; 0x2000];
    // The clock's own bytes.
    nvram[0x1FF8..].fill(0);
    let mut driver = SlapshotDriver {
        desc: rom_set.desc,
        cpu: Cpu::new(),
        board: Board {
            rom: rom_words(region("maincpu")?),
            ram: vec![0; 0x8000],
            sprites: vec![0; 0x8000],
            extra: vec![0; 0x1000],
            palette: vec![0; 0x4000],
            colours: vec![[0, 0, 0, 255]; 0x2000],
            nvram,
            layers,
            order: Tc0360Pri::new(),
            sound,
            clock: CLOCK,
            irqs: Irqs::default(),
            coins: 0xFF,
            buttons: 0xFF,
            system: 0xFF,
            sticks: 0xFF,
            test: false,
            coin_control: 0,
            guns: [0x80; 4],
            converted: 0,
            alive: 0,
        },
        shown: vec![0; 0x8000],
        list: List::default(),
        first_boot: if rom_set.desc.uses_pointer { FIRST_BOOT } else { 0 },
        tiles: decode_16x16_6bpp_f2(region("sprites")?, region("sprites_hi")?),
        pieces: Vec::with_capacity(0x400),
        clock: FrameClock::new(CLOCK, 6_000),
        picture: Picture::new(HEIGHT),
        fb: Framebuffer::new(WIDTH as u32, HEIGHT as u32),
        mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
    };
    driver.apply_config(config);
    driver.reset();
    Ok(Box::new(driver))
}
