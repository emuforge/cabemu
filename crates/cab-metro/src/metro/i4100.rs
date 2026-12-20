//! Imagetek's I4100, I4220 and I4300 video chips: three windows on tile layers of 256 x 256
//! tiles, 512 zoomed sprites, the blitter that unpacks the layers from the graphics ROMs, and
//! the interrupt registers.
//!
//! Ported from MAME 0.289 (`src/devices/video/imagetek_i4100.cpp`, BSD-3-Clause, Luca Elia,
//! David Haywood and Angelo Salese). The pictures are drawn in [`super::i4100_draw`].

use forge_state::{StateIo, Stateful};

/// Which chip it is: the I4100 has 4-bit tiles of 8 x 8 only, and the I4300 other registers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Model {
    /// I4100 052.
    I4100,
    /// I4220 071.
    I4220,
    /// I4300 095.
    I4300,
}

/// What the board fixes about a chip.
#[derive(Clone, Copy, Debug)]
pub struct Config {
    /// The chip.
    pub model: Model,
    /// The interrupt sources that vertical blank and the blitter's end raise.
    pub vblank_irq: u8,
    /// See [`Config::vblank_irq`].
    pub blit_irq: u8,
    /// Sprites show one frame late.
    pub buffered_sprites: bool,
    /// Each layer's scroll offset across and down.
    pub dx: [i32; 3],
    /// See [`Config::dx`].
    pub dy: [i32; 3],
    /// The same with the picture flipped.
    pub flip_dx: [i32; 3],
    /// See [`Config::flip_dx`].
    pub flip_dy: [i32; 3],
}

/// Layer RAM words of each layer.
pub const LAYER_WORDS: usize = 0x1_0000;
/// Cleared pixels of the graphics ROM at the end of [`I4100::pens`], for tiles that run past it.
pub const PEN_GUARD: usize = 0x100;

/// Some of 64 pixels are pen 15, which is transparent in tiles of 4 bits.
pub const MIXED: u8 = 0;
/// All of them are.
pub const CLEAR: u8 = 1;
/// None of them is.
pub const SOLID: u8 = 2;

/// What a register write asks of the board.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Effect {
    /// Nothing.
    None,
    /// The blitter started: its interrupt comes 500 us later.
    Blit,
}

/// The chip and its memories.
pub struct I4100 {
    /// What the board fixes.
    pub cfg: Config,
    /// The graphics ROMs.
    pub rom: Box<[u8]>,
    /// The graphics ROMs a 4-bit pixel to a byte, the low nibble first.
    pub pens: Box<[u8]>,
    /// What [`I4100::pens`] holds of each 32 bytes of the ROMs: [`MIXED`], [`CLEAR`] or [`SOLID`].
    pub kinds: Box<[u8]>,
    /// The layers' tiles, one after the other.
    pub vram: Box<[u16]>,
    scratch: Box<[u16]>,
    palette: Box<[u16]>,
    /// The palette as RGBA.
    pub colors: Box<[[u8; 4]; 0x1000]>,
    sprites: Box<[u16; 0x800]>,
    sprites_shown: Box<[u16; 0x800]>,
    /// The tiles set: 512 entries of a color and a first tile.
    pub tiletable: Box<[u16; 0x400]>,
    blitter: [u16; 7],
    /// Window origins: y and x of each layer.
    pub window: [u16; 6],
    /// Scroll positions: y and x of each layer.
    pub scroll: [u16; 6],
    /// Interrupt sources raised and, with a 1, held back.
    pub requested: u8,
    /// See [`I4100::requested`].
    pub disabled: u8,
    levels: [u8; 8],
    vectors: [u8; 8],
    rombank: u16,
    crtc_unlocked: bool,
    crtc: [u16; 2],
    /// Sprites drawn.
    pub sprite_count: u16,
    /// Sprite priority register.
    pub sprite_priority: u16,
    /// Sprite y and x offsets.
    pub sprite_offset: [u16; 2],
    /// The sprites' palette page.
    pub sprite_color: u16,
    /// Layers 0 to 2: 0 is the front.
    pub layer_priority: [u8; 3],
    /// The color behind everything.
    pub background: u16,
    /// The screen's center, y and x.
    pub center: [u16; 2],
    /// The screen control register.
    pub screen: u16,
}

/// The graphics ROMs as the chip sees them, from `raw` chips one after another: each 64 bits
/// hold a 16-bit word of four chips, or with `bytes` a byte of eight.
#[must_use]
pub fn gfx_rom(raw: &[u8], chip: usize, bytes: bool) -> Box<[u8]> {
    let (lanes, width) = if bytes { (8, 1) } else { (4, 2) };
    let mut out = vec![0; raw.len()];
    for (bank, raw) in out.chunks_mut(chip * lanes).zip(raw.chunks(chip * lanes)) {
        for (lane, data) in raw.chunks(chip).enumerate() {
            let at = lane * width;
            for (word, part) in bank.chunks_mut(8).zip(data.chunks(width)) {
                if let Some(to) = word.get_mut(at..at + part.len()) {
                    to.copy_from_slice(part);
                }
            }
        }
    }
    out.into_boxed_slice()
}

/// `GRBx 5551` as RGBA.
const fn color(v: u16) -> [u8; 4] {
    const fn five(v: u16) -> u8 {
        let v = (v & 31) as u8;
        v << 3 | v >> 2
    }
    [five(v >> 6), five(v >> 11), five(v >> 1), 0xFF]
}

#[inline(always)]
const fn merge(old: u16, val: u16, mask: u16) -> u16 {
    old & !mask | val & mask
}

/// The small window on a layer's upper left corner, 64 x 32 tiles, as a layer address.
#[inline(always)]
const fn corner(word: usize) -> usize {
    (word & 0x3F) | (word & 0x7C0) << 2
}

fn zeroed<const N: usize>() -> Box<[u16; N]> {
    vec![0; N].into_boxed_slice().try_into().unwrap_or_else(|_| unreachable!())
}

impl I4100 {
    /// A chip at power on with its graphics ROMs.
    #[must_use]
    pub fn new(cfg: Config, rom: Box<[u8]>) -> Self {
        let mut pens = Vec::with_capacity(rom.len() * 2 + PEN_GUARD);
        for &b in &rom {
            pens.extend([b & 15, b >> 4]);
        }
        pens.resize(rom.len() * 2 + PEN_GUARD, 15);
        let kinds = pens
            .chunks(64)
            .map(|px| match px.iter().filter(|&&p| p == 15).count() {
                0 => SOLID,
                64 => CLEAR,
                _ => MIXED,
            })
            .collect();
        let mut chip = Self {
            cfg,
            rom,
            pens: pens.into_boxed_slice(),
            kinds,
            vram: vec![0; LAYER_WORDS * 3].into_boxed_slice(),
            scratch: vec![0; 0x1000].into_boxed_slice(),
            palette: vec![0; 0x1000].into_boxed_slice(),
            colors: vec![color(0); 0x1000]
                .into_boxed_slice()
                .try_into()
                .unwrap_or_else(|_| unreachable!()),
            sprites: zeroed(),
            sprites_shown: zeroed(),
            tiletable: zeroed(),
            blitter: [0; 7],
            window: [0; 6],
            scroll: [0; 6],
            requested: 0,
            disabled: 0xFF,
            levels: [0; 8],
            vectors: [0; 8],
            rombank: 0,
            crtc_unlocked: false,
            crtc: [0; 2],
            sprite_count: 0,
            sprite_priority: 0,
            sprite_offset: [0; 2],
            sprite_color: 0,
            layer_priority: [0; 3],
            background: 0,
            center: [0; 2],
            screen: 0,
        };
        chip.reset();
        chip
    }

    /// Resets the registers; the memories keep their contents.
    pub fn reset(&mut self) {
        self.requested = 0;
        self.disabled = 0xFF;
        self.rombank = 0;
        self.crtc_unlocked = false;
        self.sprite_count = 0;
        self.sprite_priority = 0;
        self.sprite_offset = [0; 2];
        self.sprite_color = 0;
        self.layer_priority = [0; 3];
        self.background = 0;
        self.center = [0; 2];
        self.screen = 0;
    }

    /// Whether the sources raised and let through ask for the interrupt line.
    #[inline(always)]
    #[must_use]
    pub const fn irq(&self) -> bool {
        self.requested & !self.disabled != 0
    }

    /// The I4300's interrupt level: the highest that a source let through is given.
    #[must_use]
    pub fn irq_level(&self) -> u8 {
        let on = self.requested & !self.disabled;
        (0..8).filter(|i| on >> i & 1 != 0).map(|i| self.levels[i] & 7).max().unwrap_or(0)
    }

    /// The vector that the I4300 gives for interrupt `level`.
    #[must_use]
    pub const fn irq_vector(&self, level: u8) -> u8 {
        self.vectors[(level & 7) as usize]
    }

    /// Vertical blank starts: its interrupt, and the sprites to show next.
    pub fn vblank(&mut self) {
        self.requested |= 1 << self.cfg.vblank_irq;
        if self.cfg.buffered_sprites {
            self.sprites_shown.copy_from_slice(&self.sprites[..]);
        }
    }

    /// The sprite list that is drawn.
    #[inline]
    #[must_use]
    pub const fn sprite_list(&self) -> &[u16; 0x800] {
        if self.cfg.buffered_sprites { &self.sprites_shown } else { &self.sprites }
    }

    /// Reads the word at byte offset `offs` of the chip's 512 KiB.
    #[inline(always)]
    #[must_use]
    pub fn read(&self, offs: u32) -> u16 {
        let o = (offs & 0x7_FFFE) as usize;
        match o >> 12 {
            0x00..=0x5F => self.vram[o >> 1],
            0x60..=0x6F => {
                let at = (o & 0xFFFE) + (usize::from(self.rombank) << 16);
                match self.rom.get(at..at + 2) {
                    Some(b) => u16::from_be_bytes([b[0], b[1]]),
                    None => 0xFFFF,
                }
            }
            0x70 | 0x71 => self.scratch[o >> 1 & 0xFFF],
            0x72 | 0x73 => self.palette[o >> 1 & 0xFFF],
            0x74 => self.sprites[o >> 1 & 0x7FF],
            page @ 0x75..=0x77 => self.vram[(page - 0x75) * LAYER_WORDS + corner(o >> 1 & 0x7FF)],
            _ => self.read_register(o & 0x1FFE),
        }
    }

    #[cold]
    #[inline(never)]
    fn read_register(&self, o: usize) -> u16 {
        let i4300 = self.cfg.model == Model::I4300;
        match o {
            0x000..=0x7FE => self.tiletable[o >> 1],
            0x808 if i4300 => self.center[1],
            0x80A if i4300 => self.center[0],
            0x832 if i4300 => u16::from(self.requested),
            0x850..=0x85A if i4300 => self.scroll[(o - 0x850) >> 1],
            0x860..=0x86A => self.window[(o - 0x860) >> 1],
            0x850 | 0x852 if !i4300 => self.center[(o >> 1) & 1],
            0x870..=0x87A if !i4300 => self.scroll[(o - 0x870) >> 1],
            0x8A2 if !i4300 => u16::from(self.requested),
            0x800..=0x812 if !i4300 => self.read_layer_register(o & 0x1F),
            0x1700..=0x1712 if self.cfg.model != Model::I4100 => self.read_layer_register(o & 0x1F),
            _ => 0,
        }
    }

    const fn read_layer_register(&self, o: usize) -> u16 {
        match o {
            0x00 => self.sprite_count,
            0x02 => self.sprite_priority,
            0x04 | 0x06 => self.sprite_offset[(o >> 1) & 1],
            0x08 => self.sprite_color,
            0x10 => {
                let p = self.layer_priority;
                (p[2] as u16) << 4 | (p[1] as u16) << 2 | p[0] as u16
            }
            0x12 => self.background,
            _ => 0,
        }
    }

    /// Whether the picture from here on can differ for this write.
    #[inline(always)]
    pub fn shows(&self, offs: u32, val: u16, mask: u16) -> bool {
        let o = (offs & 0x7_FFFE) as usize;
        let now = match o >> 12 {
            0x00..=0x5F => self.vram[o >> 1],
            0x60..=0x71 => return false,
            0x72 | 0x73 => self.palette[o >> 1 & 0xFFF],
            0x74 => self.sprites[o >> 1 & 0x7FF],
            page @ 0x75..=0x77 => self.vram[(page - 0x75) * LAYER_WORDS + corner(o >> 1 & 0x7FF)],
            _ => {
                let interrupts =
                    if self.cfg.model == Model::I4300 { 0x820..=0x832 } else { 0x8A2..=0x8A4 };
                // The blitter draws when its last register is written.
                let o = o & 0x1FFE;
                return !(0x840..=0x84A).contains(&o) && !interrupts.contains(&o);
            }
        };
        merge(now, val, mask) != now
    }

    /// Writes the bytes of `val` that `mask` selects at byte offset `offs`.
    #[inline(always)]
    pub fn write(&mut self, offs: u32, val: u16, mask: u16) -> Effect {
        let o = (offs & 0x7_FFFE) as usize;
        match o >> 12 {
            0x00..=0x5F => {
                let w = &mut self.vram[o >> 1];
                *w = merge(*w, val, mask);
            }
            0x60..=0x6F => {}
            0x70 | 0x71 => {
                let w = &mut self.scratch[o >> 1 & 0xFFF];
                *w = merge(*w, val, mask);
            }
            0x72 | 0x73 => {
                let i = o >> 1 & 0xFFF;
                let v = merge(self.palette[i], val, mask);
                self.palette[i] = v;
                self.colors[i] = color(v);
            }
            0x74 => {
                let w = &mut self.sprites[o >> 1 & 0x7FF];
                *w = merge(*w, val, mask);
            }
            page @ 0x75..=0x77 => {
                let w = &mut self.vram[(page - 0x75) * LAYER_WORDS + corner(o >> 1 & 0x7FF)];
                *w = merge(*w, val, mask);
            }
            _ => return self.write_register(o & 0x1FFE, val, mask),
        }
        Effect::None
    }

    #[inline(never)]
    fn write_register(&mut self, o: usize, val: u16, mask: u16) -> Effect {
        let i4300 = self.cfg.model == Model::I4300;
        let set = |w: &mut u16| *w = merge(*w, val, mask);
        let low = mask & 0xFF != 0;
        match o {
            0x000..=0x7FE => set(&mut self.tiletable[o >> 1]),
            0x840..=0x84C => {
                let i = (o - 0x840) >> 1;
                set(&mut self.blitter[i]);
                if i == 6 {
                    self.blit();
                    return Effect::Blit;
                }
            }
            0x860..=0x86A => set(&mut self.window[(o - 0x860) >> 1]),
            _ if i4300 => match o {
                0x800 => self.crtc_unlocked = val & 1 != 0,
                0x802 | 0x804 => self.write_crtc(o == 0x802, val, mask),
                0x808 => set(&mut self.center[1]),
                0x80A => set(&mut self.center[0]),
                0x80E => self.screen = val,
                0x810..=0x81E if low => self.levels[(o >> 1) & 7] = val as u8,
                0x820..=0x82E if low => self.vectors[(o >> 1) & 7] = val as u8,
                0x830 if low => self.disabled = val as u8,
                0x832 if low => self.acknowledge(val as u8),
                0x850..=0x85A => set(&mut self.scroll[(o - 0x850) >> 1]),
                0x870 => set(&mut self.rombank),
                0x1700..=0x1712 => self.write_layer_register(o & 0x1F, val, mask),
                _ => {}
            },
            0x850 | 0x852 => set(&mut self.center[(o >> 1) & 1]),
            0x870..=0x87A => set(&mut self.scroll[(o - 0x870) >> 1]),
            0x880 | 0x890 => self.write_crtc(o == 0x890, val, mask),
            0x8A0 => self.crtc_unlocked = val & 1 != 0,
            0x8A2 if low => self.acknowledge(val as u8),
            0x8A4 if low => self.disabled = val as u8,
            0x8AA => set(&mut self.rombank),
            0x8AC => self.screen = val,
            // Blazing Tornado writes other values at 802, which the I4220 does not take there.
            0x802 if self.cfg.model == Model::I4220 => {}
            0x800..=0x812 => self.write_layer_register(o & 0x1F, val, mask),
            0x1700..=0x1712 if self.cfg.model == Model::I4220 => {
                self.write_layer_register(o & 0x1F, val, mask);
            }
            _ => {}
        }
        Effect::None
    }

    const fn write_crtc(&mut self, across: bool, val: u16, mask: u16) {
        if self.crtc_unlocked {
            let w = &mut self.crtc[across as usize];
            *w = merge(*w, val, mask);
        }
    }

    const fn write_layer_register(&mut self, o: usize, val: u16, mask: u16) {
        match o {
            0x00 => self.sprite_count = merge(self.sprite_count, val, mask),
            0x02 => self.sprite_priority = merge(self.sprite_priority, val, mask),
            0x04 | 0x06 => {
                let w = &mut self.sprite_offset[(o >> 1) & 1];
                *w = merge(*w, val, mask);
            }
            0x08 => self.sprite_color = merge(self.sprite_color, val, mask),
            0x10 => {
                self.layer_priority = [val as u8 & 3, (val >> 2) as u8 & 3, (val >> 4) as u8 & 3];
            }
            0x12 => self.background = merge(self.background, val, mask) & 0xFFF,
            _ => {}
        }
    }

    /// Acknowledges the sources in `bits`. Sources 5 to 7 come from outside and end by themselves.
    const fn acknowledge(&mut self, bits: u8) {
        self.requested &= !(bits & 0x1F);
    }

    /// Unpacks tiles from the graphics ROMs into a layer, the high or the low bytes.
    ///
    /// Without a layer to write to it runs to the stop code all the same and interrupts: Puzzli's
    /// list of blits can go around through entries that were never filled, and waits for each.
    /// MAME ignores such a blit, and the game hangs if it gets there.
    fn blit(&mut self) {
        let long = |i: usize| u32::from(self.blitter[i]) << 16 | u32::from(self.blitter[i + 1]);
        let (layer, from, to) = (long(0), long(2), long(4));
        if self.rom.is_empty() {
            return;
        }
        let len = self.rom.len();
        let rom = &self.rom;
        let mut src = from as usize % len;
        let mut next = || {
            let b = rom[src];
            src += 1;
            if src == len {
                src = 0;
            }
            b
        };
        let vram = match layer {
            1..=3 => &mut self.vram[(layer as usize - 1) * LAYER_WORDS..][..LAYER_WORDS],
            _ => &mut [],
        };
        let (shift, keep) = if to & 0x80 != 0 { (0, 0xFF00) } else { (8, 0x00FF) };
        let mut dst = (to >> 8) as usize;
        let start = dst & 0xFF;
        let mut put = |dst: &mut usize, b: u8| {
            if let Some(w) = vram.get_mut(*dst & 0xFFFF) {
                *w = *w & keep | u16::from(b) << shift;
            }
            *dst = *dst & !0xFF | (*dst + 1) & 0xFF;
        };
        // A stream without a stop code would never end: no more than the ROM holds is read.
        for _ in 0..len {
            let op = next();
            let count = usize::from(!op & 0x3F) + 1;
            match op >> 6 {
                0 if op == 0 => return,
                0 => {
                    for _ in 0..count {
                        let b = next();
                        put(&mut dst, b);
                    }
                }
                1 => {
                    let mut b = next();
                    for _ in 0..count {
                        put(&mut dst, b);
                        b = b.wrapping_add(1);
                    }
                }
                2 => {
                    let b = next();
                    for _ in 0..count {
                        put(&mut dst, b);
                    }
                }
                _ if op == 0xC0 => dst = (dst + 0x100) & !0xFF | start,
                _ => dst += count,
            }
        }
    }

    /// The blitter's interrupt, 500 us after it started.
    pub const fn blit_done(&mut self) {
        self.requested |= 1 << self.cfg.blit_irq;
    }

    /// Screen control bits 8 to 10, which leave the chip.
    #[must_use]
    pub const fn ext_ctrl(&self) -> u8 {
        (self.screen >> 8) as u8 & 7
    }
}

impl Stateful for I4100 {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"I410", 1, |io, _| {
            for m in [
                &mut self.vram[..],
                &mut self.scratch,
                &mut self.palette,
                &mut self.sprites[..],
                &mut self.sprites_shown[..],
                &mut self.tiletable[..],
                &mut self.blitter,
                &mut self.window,
                &mut self.scroll,
                &mut self.crtc,
                &mut self.sprite_offset,
                &mut self.center,
            ] {
                m.iter_mut().for_each(|w| w.state(io));
            }
            io.bytes(&mut self.levels);
            io.bytes(&mut self.vectors);
            io.bytes(&mut self.layer_priority);
            self.requested.state(io);
            self.disabled.state(io);
            self.rombank.state(io);
            self.crtc_unlocked.state(io);
            self.sprite_count.state(io);
            self.sprite_priority.state(io);
            self.sprite_color.state(io);
            self.background.state(io);
            self.screen.state(io);
            if io.loading() {
                for p in &mut self.layer_priority {
                    *p &= 3;
                }
                self.background &= 0xFFF;
                for (c, &v) in self.colors.iter_mut().zip(self.palette.iter()) {
                    *c = color(v);
                }
            }
        });
    }
}
