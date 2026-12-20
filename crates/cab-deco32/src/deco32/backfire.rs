//! Backfire! (board DE-0432-2): the small 156 boards' parts twice over, for two screens side by side
//! and two players, each with a 52 for sprites and a playfield of both 141 tilemap chips.
//!
//! The processor runs at 28 MHz, as in MAME, whose authors found the games slow at the 7 MHz that
//! a pin measures.
//!
//! From MAME 0.289's `backfire.cpp`, `deco156.cpp`, `deco16ic.cpp`, `decospr.cpp` and `adc0808.cpp`
//! (BSD-3-Clause, David Haywood, Bryan McPhail, Dirk Best).

use cab_board::drive::Drive;
use cab_board::{ArcadeDriver, ControlHint, CpuMode, DriverConfig, FrameInput, VideoFrame};
use cab_dataeast::dataeast::shared::{
    Deco16Ic, Deco16Size, DecoLineStyle, DecoSpr, DecodedGfx, deco56_decrypt_gfx,
};
use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE};
use forge_arm26::{Arm26, Bus};
use forge_eeprom::microwire16::Eeprom93c46;
use forge_state::{StateIo, Stateful};

use super::arm::{self, Divider, Ram, merge, merge16, set_word, word};
use super::beam::{Beam, Blank};
use super::deco156::{descramble_sound, from_555, to_555};
use super::fghthist::decrypt_156;
use super::inputs;
use super::sound::{FULL, Pcm};
use super::video::{HEIGHT, Line, TOP, WIDTH, decode_pairs};

/// Registered driver ID.
pub const DRIVER_ID: &str = "deco32_backfire";

/// The processor's clock, and the sound chip's before its divider.
const CLOCK: u64 = 28_000_000;
/// The raster line where vertical blank starts.
const VBLANK: u32 = 248;
/// Processor clocks from the start of a conversion until it is in progress, and until it is done: 2
/// and 66 clocks of the ADC0808, at MAME's guess of 1 MHz.
const CONVERSION: (u64, u64) = (2 * 28, 66 * 28);

/// One player's screen.
struct Screen {
    sprites: Box<[u16; 0x800]>,
    /// 0 has the sprites in front; 2 has the second chip's playfield before half of them.
    priority: u32,
    /// The sprite layer: colour byte and pen of the front sprite at each pixel.
    layer: Vec<u16>,
    layer_valid: bool,
    pens: Vec<[u16; WIDTH]>,
}

impl Screen {
    fn new() -> Self {
        Self {
            sprites: Box::new([0; 0x800]),
            priority: 0,
            layer: vec![0; WIDTH * HEIGHT],
            layer_valid: false,
            pens: vec![[0; WIDTH]; HEIGHT],
        }
    }
}

/// Everything on the processor's bus.
struct Hw {
    rom: Box<[u32; 0x4_0000]>,
    ram: Ram<0x8000>,
    palette: Box<[u32; 0x800]>,
    tiles: [Deco16Ic; 2],
    scroll: [Box<[u16; 0x400]>; 4],
    screens: [Screen; 2],
    divider: Divider,
    eeprom: Eeprom93c46,
    vblank_irq: bool,
    pcm: Pcm,
    beam: Beam,
    ports: [u32; 2],
    /// The steering wheels, and the one that is converted since a cycle.
    wheels: [u8; 2],
    channel: u8,
    converting: u64,
    gfx: Gfx,
    /// The lines drawn so far.
    drawn: usize,
    frame: Vec<[u8; 4]>,
    render: bool,
    render_audio: bool,
}

/// The tiles of each tilemap chip, small and large, and of the sprites.
struct Gfx {
    tiles: [[DecodedGfx; 2]; 2],
    sprites: DecodedGfx,
    chip: DecoSpr,
}

impl Hw {
    /// Draws the lines that the beam has passed, before something they depend on changes.
    fn catch_up_picture(&mut self, now: u64) {
        if self.render && !self.beam.in_vblank(now) {
            let line = self.beam.position(now).0 as usize;
            self.draw(line.saturating_sub(TOP as usize).min(HEIGHT));
        }
    }

    /// Draws both screens down to line `to`.
    fn draw(&mut self, to: usize) {
        let odd = self.beam.odd();
        let lines = self.drawn..to;
        self.drawn = self.drawn.max(to);
        if lines.is_empty() {
            return;
        }
        for (side, screen) in self.screens.iter_mut().enumerate() {
            if !screen.layer_valid {
                let list = &screen.sprites[..];
                self.gfx.chip.draw_list(
                    &mut screen.layer,
                    WIDTH,
                    TOP,
                    &self.gfx.sprites,
                    list,
                    odd,
                );
                screen.layer_valid = true;
            }
            let base = side as u16 * 0x400;
            let over = screen.priority == 2;
            for y in lines.clone() {
                let mut line = Line::new(base | 0x100);
                for k in if over { [0, 1] } else { [1, 0] } {
                    let bank = u32::from(self.tiles[k].layers[side].bankval);
                    let style = DecoLineStyle {
                        gfx_8x8: &self.gfx.tiles[k][0],
                        gfx_16x16: &self.gfx.tiles[k][1],
                        scroll: &self.scroll[k * 2 + side][..],
                        bank: (bank >> 3 & 4 | bank >> 5 & 2 | bank >> 4 & 1) << 12,
                        depth: 4,
                        base: (0, 0),
                        priority: if over && k == 1 { 4 } else { 1 },
                        opaque: false,
                    };
                    let raster = y as i32 + TOP;
                    self.tiles[k].draw_line(side, raster, &style, line.out(), |_, _| {});
                }
                let sprites = &screen.layer[y * WIDTH..][..WIDTH];
                for ((pen, pri), &s) in line.pens.iter_mut().zip(&line.pri).zip(sprites) {
                    // Colour bit 5 has a sprite go under the playfield in front.
                    if s & 0xF != 0 && (s & 0x2000 == 0 || pri & 4 == 0) {
                        *pen = base + 0x200 + (s >> 4 & 0x1F0) + (s & 0xF);
                    }
                }
                screen.pens[y] = line.pens;
            }
        }
    }

    /// Finishes the frame's picture: the palette applies to all of it.
    fn finish_picture(&mut self) {
        self.draw(HEIGHT);
        let rows = self.frame.as_chunks_mut::<WIDTH>().0;
        for (side, screen) in self.screens.iter().enumerate() {
            for (row, pens) in rows.iter_mut().skip(side).step_by(2).zip(&screen.pens) {
                for (out, &pen) in row.iter_mut().zip(pens) {
                    let colour = self.palette[usize::from(pen & 0x7FF)];
                    *out = (colour | 0xFF00_0000).to_le_bytes();
                }
            }
        }
    }

    fn run_sound(&mut self, now: u64) {
        let to = self.beam.ticks(now, CLOCK);
        self.pcm.run_to(to, FULL, false, self.render_audio);
    }

    #[cold]
    fn read_io(&mut self, addr: u32, now: u64) -> u32 {
        let at = addr as usize >> 2;
        let half = |v: u16| u32::from(v) | 0xFFFF_0000;
        match addr {
            0x10_0000..=0x10_001F | 0x13_0000..=0x13_001F => {
                half(self.tiles[usize::from(addr >= 0x13_0000)].control_r(at & 7))
            }
            0x11_0000..=0x11_1FFF => half(self.tiles[0].vram_r(0, at & 0x7FF)),
            0x11_4000..=0x11_5FFF => half(self.tiles[0].vram_r(1, at & 0x7FF)),
            0x14_0000..=0x14_1FFF => half(self.tiles[1].vram_r(0, at & 0x7FF)),
            0x14_4000..=0x14_5FFF => half(self.tiles[1].vram_r(1, at & 0x7FF)),
            0x12_0000..=0x12_0FFF => half(self.scroll[0][at & 0x3FF]),
            0x12_4000..=0x12_4FFF => half(self.scroll[1][at & 0x3FF]),
            0x15_0000..=0x15_0FFF => half(self.scroll[2][at & 0x3FF]),
            0x15_4000..=0x15_4FFF => half(self.scroll[3][at & 0x3FF]),
            0x16_0000..=0x16_1FFF => to_555(self.palette[at & 0x7FF]).into(),
            0x18_4000..=0x18_5FFF => half(self.screens[0].sprites[at & 0x7FF]),
            0x18_C000..=0x18_DFFF => half(self.screens[1].sprites[at & 0x7FF]),
            0x19_0000..=0x19_0003 => {
                let vblank = if self.beam.in_vblank(now) { 0x50_0000 } else { 0 };
                let data = u32::from(self.eeprom.output_at(now)) << 24;
                let since = now.wrapping_sub(self.converting);
                let done = !(CONVERSION.0..CONVERSION.1).contains(&since);
                self.ports[0] | vblank | data | u32::from(done) << 26
            }
            0x19_4000..=0x19_4003 => self.ports[1],
            0x1A_8000..=0x1A_8003 => self.screens[0].priority,
            0x1A_C000..=0x1A_C003 => self.screens[1].priority,
            0x1C_0000..=0x1C_0007 => {
                self.run_sound(now);
                self.pcm.read(at as u8 & 1).into()
            }
            0x1E_4000..=0x1E_4003 => {
                self.wheels.get(usize::from(self.channel)).copied().unwrap_or(0).into()
            }
            0x1E_8000..=0x1E_8007 => {
                (self.channel, self.converting) = (at as u8 & 1, now);
                0
            }
            _ => 0,
        }
    }

    #[inline(never)]
    fn write_io(&mut self, addr: u32, data: u32, mask: u32, now: u64) {
        let at = addr as usize >> 2;
        let (half, half_mask) = (data as u16, mask as u16);
        match addr {
            0x10_0000..=0x10_001F | 0x13_0000..=0x13_001F => {
                self.catch_up_picture(now);
                self.tiles[usize::from(addr >= 0x13_0000)].control_w(at & 7, half, half_mask);
            }
            0x11_0000..=0x11_1FFF => self.tiles[0].vram_w(0, at & 0x7FF, half, half_mask),
            0x11_4000..=0x11_5FFF => self.tiles[0].vram_w(1, at & 0x7FF, half, half_mask),
            0x14_0000..=0x14_1FFF => self.tiles[1].vram_w(0, at & 0x7FF, half, half_mask),
            0x14_4000..=0x14_5FFF => self.tiles[1].vram_w(1, at & 0x7FF, half, half_mask),
            0x12_0000..=0x12_0FFF => merge16(&mut self.scroll[0][at & 0x3FF], data, mask),
            0x12_4000..=0x12_4FFF => merge16(&mut self.scroll[1][at & 0x3FF], data, mask),
            0x15_0000..=0x15_0FFF => merge16(&mut self.scroll[2][at & 0x3FF], data, mask),
            0x15_4000..=0x15_4FFF => merge16(&mut self.scroll[3][at & 0x3FF], data, mask),
            0x16_0000..=0x16_1FFF => {
                let cell = &mut self.palette[at & 0x7FF];
                let mut raw = to_555(*cell);
                merge16(&mut raw, data, mask);
                *cell = from_555(raw);
            }
            0x18_4000..=0x18_5FFF | 0x18_C000..=0x18_DFFF => {
                let screen = &mut self.screens[usize::from(addr >= 0x18_C000)];
                merge16(&mut screen.sprites[at & 0x7FF], data, mask);
                screen.layer_valid = false;
            }
            0x1A_4000..=0x1A_4003 if mask & 0xFF != 0 => {
                self.eeprom.wire_at(data & 4 != 0, data & 2 != 0, data & 1 != 0, now);
            }
            0x1A_8000..=0x1A_8003 | 0x1A_C000..=0x1A_C003 => {
                let priority = &mut self.screens[usize::from(addr >= 0x1A_C000)].priority;
                *priority = merge(*priority, data, mask);
            }
            0x1B_0000..=0x1B_0003 => self.vblank_irq = false,
            0x1C_0000..=0x1C_0007 if mask & 0xFF != 0 => {
                self.run_sound(now);
                self.pcm.write(at as u8 & 1, data as u8);
            }
            _ => {}
        }
    }
}

impl Bus for Hw {
    fn coprocessor(&mut self, op: u32, val: u32) -> Option<(u32, u8)> {
        self.divider.run(op, val)
    }

    #[inline(always)]
    fn read32(&mut self, addr: u32, now: u64) -> u32 {
        match addr >> 15 {
            0..=0x1F => self.rom[addr as usize >> 2 & 0x3_FFFF],
            0x2E => word(&self.ram, addr),
            _ => self.read_io(addr, now),
        }
    }

    #[inline(always)]
    fn read8(&mut self, addr: u32, now: u64) -> u8 {
        (self.read32(addr & !3, now) >> ((addr & 3) * 8)) as u8
    }

    #[inline(always)]
    fn write32(&mut self, addr: u32, val: u32, now: u64) {
        match addr >> 15 {
            0x2E => set_word(&mut self.ram, addr, val),
            _ => self.write_io(addr, val, u32::MAX, now),
        }
    }

    #[inline(always)]
    fn write8(&mut self, addr: u32, val: u8, now: u64) {
        match addr >> 15 {
            0x2E => self.ram[addr as usize & 0x7FFF] = val,
            _ => {
                let all = u32::from(val) * 0x0101_0101;
                self.write_io(addr & !3, all, 0xFF << ((addr & 3) * 8), now);
            }
        }
    }

    #[inline(always)]
    fn fetch(&mut self, addr: u32) -> u32 {
        if addr < 0x10_0000 {
            self.rom[addr as usize >> 2 & 0x3_FFFF]
        } else {
            self.read32(addr, 0)
        }
    }

    #[inline(always)]
    fn irq(&self) -> bool {
        self.vblank_irq
    }

    #[inline(always)]
    fn read_is_pure(&self, addr: u32) -> bool {
        matches!(addr >> 15, 0..=0x1F | 0x2E)
    }
}

/// The board.
pub struct Backfire {
    desc: &'static RomSetDesc,
    cpu: Arm26,
    hw: Hw,
    mixer: AudioMixer,
    config: DriverConfig,
}

impl Backfire {
    /// Puts the board together from `set`'s ROMs.
    ///
    /// # Errors
    /// When a region is missing.
    pub fn new(set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let mut rom = arm::program::<0x4_0000>(set.require_region("maincpu")?);
        let plain = decrypt_156(&rom[..]);
        rom.copy_from_slice(&plain);
        // Each 2 MiB ROM holds a half of two pairs of planes, its middle quarters swapped.
        let mut tiles1 = vec![0; 0x40_0000];
        let parts = set.require_region("tiles1")?.as_chunks::<0x8_0000>().0;
        for (n, part) in parts.iter().enumerate() {
            let quarter = [0, 2, 1, 3][n & 3];
            tiles1[(quarter * 2 + n / 4) << 19..][..0x8_0000].copy_from_slice(part);
        }
        deco56_decrypt_gfx(&mut tiles1);
        let mut tiles2 = set.require_region("tiles2")?.to_vec();
        deco56_decrypt_gfx(&mut tiles2);
        // Only the first sound ROM is wired the odd way.
        let mut samples = set.require_region("ymz")?.to_vec();
        let first = descramble_sound(&samples[..0x20_0000]);
        samples[..0x20_0000].copy_from_slice(&first);
        let mut chip = DecoSpr::new();
        (chip.raw_shift, chip.flip_screen) = (8, true);
        let size = Deco16Size::Size64x32;
        let mut board = Self {
            desc: set.desc,
            cpu: arm::cpu(),
            hw: Hw {
                rom,
                ram: arm::ram(),
                palette: Box::new([0; 0x800]),
                tiles: [
                    Deco16Ic::new(size, size, 0x00, 0x40),
                    Deco16Ic::new(size, size, 0x10, 0x50),
                ],
                scroll: std::array::from_fn(|_| Box::new([0; 0x400])),
                screens: [Screen::new(), Screen::new()],
                divider: Divider::default(),
                eeprom: arm::eeprom(CLOCK),
                vblank_irq: false,
                pcm: Pcm::new(samples, 2),
                beam: Beam::new(CLOCK, (60, 1), 256, VBLANK, Blank::Micros(2500)),
                ports: [0xFAAF_FFFF, u32::MAX],
                wheels: [0x80; 2],
                channel: 0,
                converting: 0,
                gfx: Gfx {
                    tiles: [&tiles1, &tiles2]
                        .map(|rom| [decode_pairs(rom, 2, 8), decode_pairs(rom, 2, 16)]),
                    // The ROMs of the two screens are the same.
                    sprites: decode_pairs(set.require_region("sprites1")?, 2, 16),
                    chip,
                },
                drawn: 0,
                frame: vec![[0, 0, 0, 0xFF]; 2 * WIDTH * HEIGHT],
                render: true,
                render_audio: true,
            },
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            config: *config,
        };
        board.apply_config(config);
        board.reset();
        Ok(board)
    }

    fn set_inputs(&mut self, input: &FrameInput) {
        for player in 0..2 {
            let pad = input.pads[player];
            let drive = Drive::read(input, player);
            // The cabinet has an 8-way lever: the car turns to where it points.
            let mut low = inputs::stick(pad, 0, false) | 0xFF00;
            for (bit, on) in [
                (4, drive.gas_on()),
                (5, drive.brake_on()),
                (6, drive.extra[0]),
                (7, pad.has(cab_board::ArcadePad::START)),
            ] {
                low = inputs::low(low, bit, on);
            }
            let mut high = 0xFFFF;
            high = inputs::low(high, 0, pad.has(cab_board::ArcadePad::COIN));
            high = inputs::low(high, 2, pad.has(cab_board::ArcadePad::SERVICE));
            if player == 0 {
                high = inputs::low(high & 0xFAAF, 3, inputs::test(input));
            }
            self.hw.ports[player] = u32::from(high) << 16 | u32::from(low);
            self.hw.wheels[player] = drive.steer_in(0xE0, 0x20);
        }
    }
}

impl ArcadeDriver for Backfire {
    /// Two monitors side by side.
    fn monitors(&self) -> (u32, u32) {
        (2, 1)
    }

    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "Data East 156 (ARM, 28 MHz), YMZ280B, 2x 141, 2x 52, two screens".into()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.set_inputs(input);
        let hw = &mut self.hw;
        (hw.render, hw.render_audio, hw.drawn) = (render_video, render_audio, 0);
        hw.screens.iter_mut().for_each(|s| s.layer_valid = false);
        if hw.beam.begin() {
            hw.vblank_irq = true;
        }
        arm::run(&mut self.cpu, hw, hw.beam.end());
        if render_video {
            hw.finish_picture();
        }
        hw.run_sound(hw.beam.end());
        self.mixer.begin_frame(hw.beam.samples(DEFAULT_SAMPLE_RATE));
        hw.pcm.mix(&mut self.mixer, 256);
        self.mixer.finish_frame(false);
    }

    fn reset(&mut self) {
        let hw = &mut self.hw;
        hw.ram.fill(0);
        hw.palette.fill(0);
        hw.tiles.iter_mut().for_each(Deco16Ic::reset);
        hw.scroll.iter_mut().for_each(|s| s.fill(0));
        for screen in &mut hw.screens {
            screen.sprites.fill(0);
            screen.priority = 0;
        }
        hw.eeprom.power_on();
        hw.divider = Divider::default();
        (hw.vblank_irq, hw.channel, hw.converting) = (false, 0, 0);
        hw.pcm.reset();
        hw.beam.reset();
        self.cpu = arm::cpu();
        self.cpu.set_idle_skip(self.config.cpu != CpuMode::Plain);
        self.mixer.reset();
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame {
            width: 2 * WIDTH as u32,
            height: HEIGHT as u32,
            rgba: self.hw.frame.as_flattened(),
        }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.config = *config;
        self.hw.beam.percent = config.cpu_speed_percent.clamp(25, 400);
        self.cpu.set_idle_skip(config.cpu != CpuMode::Plain);
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"BKFR", 1, |io, _| {
            self.cpu.state(io);
            let hw = &mut self.hw;
            io.bytes(&mut hw.ram[..]);
            u32::states(&mut hw.palette[..], io);
            hw.tiles.iter_mut().for_each(|t| t.state(io));
            hw.scroll.iter_mut().for_each(|s| u16::states(&mut s[..], io));
            for screen in &mut hw.screens {
                u16::states(&mut screen.sprites[..], io);
                screen.priority.state(io);
            }
            hw.divider.state(io);
            hw.eeprom.state(io);
            hw.vblank_irq.state(io);
            hw.channel.state(io);
            hw.converting.state(io);
            hw.pcm.state(io);
            hw.beam.state(io);
        });
    }

    fn nvram(&self) -> Option<&[u8]> {
        Some(self.hw.eeprom.data())
    }

    fn load_nvram(&mut self, data: &[u8]) {
        self.hw.eeprom.load(data);
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.hw.ram[..])
    }

    fn left_stick_is_pad(&self) -> bool {
        true
    }

    fn control_hints(&self) -> Vec<ControlHint> {
        vec![("Left stick, D-pad", "drive that way"), ("R2 or A", "gas"), ("L2 or B", "brake")]
    }
}

/// Creates the board.
///
/// # Errors
/// When a ROM region is missing.
pub fn create_driver(
    set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(Backfire::new(set, config)?))
}

#[cfg(test)]
mod tests {
    use super::*;
    use cab_board::ArcadePad;

    #[test]
    fn the_left_stick_by_itself_moves_the_lever_as_the_d_pad_does() {
        let desc = &super::super::backfire_roms::ROM_SETS[0];
        let entries = desc.regions.iter().flat_map(|r| r.entries);
        let files: Vec<(&str, Vec<u8>)> = entries.map(|e| (e.name, vec![0; e.size])).collect();
        let files: Vec<(&str, &[u8])> = files.iter().map(|(n, d)| (*n, d.as_slice())).collect();
        let zip = cab_rom::build_stored_zip(&files);
        let set = cab_rom::load_rom_set(desc, &zip, &cab_rom::EmptyRomSource).expect("a set");
        let mut board = Backfire::new(&set, &DriverConfig::default()).expect("a board");
        for (x, y, button) in [
            (32_767, 0, ArcadePad::RIGHT),
            (-32_767, 0, ArcadePad::LEFT),
            (0, 32_767, ArcadePad::UP),
            (0, -32_767, ArcadePad::DOWN),
        ] {
            for player in 0..2 {
                let (mut stick, mut d_pad) = (FrameInput::default(), FrameInput::default());
                stick.axes[player] = [x, y, 0, 0];
                assert!(board.left_stick_is_pad());
                stick.pads[player] = stick.left_stick_as_pad(player);
                d_pad.pads[player] = ArcadePad(button);
                board.set_inputs(&d_pad);
                let ports = board.hw.ports;
                board.set_inputs(&stick);
                assert_eq!(board.hw.ports, ports);
                board.set_inputs(&FrameInput::default());
                assert_ne!(board.hw.ports, ports);
            }
        }
    }
}
