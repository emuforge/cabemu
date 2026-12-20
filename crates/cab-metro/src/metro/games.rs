//! What each game's board is made of: clocks, address decoding, interrupts and DIP switches,
//! as MAME 0.289's `src/mame/metro/metro.cpp` (BSD-3-Clause) gives them.

use cab_rom::RomSetDesc;

use super::i4100::{Config, Model};

/// What answers in a megabyte of the 68000's addresses. The ROM comes before any.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    /// Nothing.
    Open,
    /// The work RAM, sixteen times.
    Ram,
    /// The Imagetek chip.
    Vdp,
    /// Controls, coins and the sound latch ([`Io`]).
    Io,
    /// The DIP switches as a matrix.
    Matrix,
    /// The YMF278B.
    Ymf,
    /// The MSM6295.
    Oki,
    /// The MSM6295's bank.
    OkiBank,
    /// The ES8712.
    Es,
    /// The YM2413.
    Opll,
    /// The 053936's map, its line RAM and its registers.
    RozRam,
    /// See [`Page::RozRam`].
    RozLine,
    /// See [`Page::RozRam`].
    RozCtrl,
}

/// The order of the ports on [`Page::Io`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Io {
    /// The Karate Tournament.
    Karatour,
    /// Last Fortress, Pang Pom's, Sky Alert.
    Lastfort,
    /// The later uPD78C10 boards.
    Daitorid,
    /// The YMF278B boards.
    Balcube,
    /// Battle Bubble.
    Batlbubl,
    /// Varia Metal.
    Vmetal,
    /// Blazing Tornado, Grand Striker 2.
    Blzntrnd,
    /// Mouja, whose ports are on the I4300.
    Mouja,
    /// Hyper Duel and Magical Error.
    Hyprduel,
}

/// The interrupts that the board adds to the chip's own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Irq {
    /// None.
    Plain,
    /// Source 5 during vertical blank, when the chip's control pin 0 lets it.
    Blank,
    /// Source 1 at each line, and source 4 with vertical blank.
    Line,
}

/// Whether what a program writes during the picture shows from the next line on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Raster {
    /// The picture is drawn at its end.
    Frame,
    /// Each line is drawn as it starts.
    Line,
}

/// The sound hardware.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SoundKind {
    /// uPD78C10 and MSM6295 (its pin 7 level), with a YM2151 (`opm`) or a YM2413.
    Upd {
        /// YM2151.
        opm: bool,
        /// The MSM6295's divider: 132, not 165.
        pin7: bool,
    },
    /// YMF278B.
    Opl4,
    /// ES8712, MSM6585 and MSM6295.
    Es8712,
    /// Z80 and YM2610.
    Z80,
    /// YM2413 and MSM6295 on the 68000's bus.
    Direct,
}

impl SoundKind {
    /// Whether a uPD78C10 takes commands through the Imagetek chip's addresses.
    #[must_use]
    pub const fn is_upd(self) -> bool {
        matches!(self, Self::Upd { .. })
    }
}

/// A game's board.
#[derive(Debug)]
pub struct Game {
    /// The set it is for (and that set's clones).
    pub name: &'static str,
    /// The 68000's clock.
    pub main_hz: u64,
    /// Addresses by megabyte.
    pub pages: [Page; 16],
    /// The ports' order.
    pub io: Io,
    /// The Imagetek chip.
    pub video: Config,
    /// Its interrupt level on an autovectored board.
    pub vdp_level: u8,
    /// The sound hardware's interrupt level, or 0.
    pub snd_level: u8,
    /// Rate of interrupt source 4, or 0.
    pub periodic_hz: u64,
    /// The board's own interrupts.
    pub irq: Irq,
    /// When the picture is drawn.
    pub raster: Raster,
    /// The sound hardware.
    pub sound: SoundKind,
    /// The 053936's offsets and whether its tiles are 16 x 16.
    pub roz: Option<(i32, i32, bool)>,
    /// The graphics ROMs are eight chips of a byte, not four of a word.
    pub gfx_bytes: bool,
    /// Puts the graphics ROMs' data lines in order.
    pub unscramble: fn(&mut [u8]),
    /// The DIP switches as the board ships.
    pub dsw: [u16; 2],
}

const fn video(model: Model) -> Config {
    Config {
        model,
        vblank_irq: if matches!(model, Model::I4300) { 1 } else { 0 },
        blit_irq: 2,
        buffered_sprites: false,
        dx: [0; 3],
        dy: [0; 3],
        flip_dx: [0; 3],
        flip_dy: [0; 3],
    }
}

/// Layers offset across, the other way with the picture flipped.
const fn shifted(mut c: Config, dx: [i32; 3]) -> Config {
    c.dx = dx;
    c.flip_dx = [-dx[0], -dx[1], -dx[2]];
    c
}

/// The chip on Technosoft's boards.
#[must_use]
pub const fn hyprduel_video() -> Config {
    Config { buffered_sprites: true, ..video(Model::I4220) }
}

const fn pages(of: &[(usize, Page)]) -> [Page; 16] {
    let mut out = [Page::Open; 16];
    let mut i = 0;
    while i < of.len() {
        out[of[i].0] = of[i].1;
        i += 1;
    }
    out
}

const fn straight(_: &mut [u8]) {}

/// The even bytes' data lines are turned around.
fn reversed(rom: &mut [u8]) {
    for w in rom.as_chunks_mut::<2>().0 {
        w[0] = w[0].reverse_bits();
    }
}

/// Dharma Doujou: some data lines of the odd bytes change places.
fn dharma(rom: &mut [u8]) {
    let pick = |v: u8, lines: [u8; 8]| lines.iter().fold(0, |out, &n| out << 1 | v >> n & 1);
    for w in rom.as_chunks_mut::<4>().0 {
        w[1] = pick(w[1], [7, 3, 2, 4, 5, 6, 1, 0]);
        w[3] = pick(w[3], [7, 2, 5, 4, 3, 6, 1, 0]);
    }
}

const UPD_OPLL: SoundKind = SoundKind::Upd { opm: false, pin7: true };
const UPD_OPM: SoundKind = SoundKind::Upd { opm: true, pin7: true };

/// The boards of 1992: I4100, 68000 at 12 MHz, uPD78C10.
const VG420: Game = Game {
    name: "",
    main_hz: 12_000_000,
    pages: [Page::Open; 16],
    io: Io::Lastfort,
    video: video(Model::I4100),
    vdp_level: 2,
    snd_level: 0,
    periodic_hz: 480,
    irq: Irq::Plain,
    raster: Raster::Frame,
    sound: UPD_OPLL,
    roz: None,
    gfx_bytes: false,
    unscramble: straight,
    dsw: [0xFFFF; 2],
};

/// The later ones with an I4220.
const MTR5260: Game = Game { io: Io::Daitorid, video: video(Model::I4220), ..VG420 };

/// The YMF278B boards: no sound processor, 68000 at 16 MHz.
const OPL4: Game = Game {
    main_hz: 16_000_000,
    io: Io::Balcube,
    video: shifted(video(Model::I4220), [2; 3]),
    vdp_level: 1,
    snd_level: 2,
    sound: SoundKind::Opl4,
    unscramble: reversed,
    ..VG420
};

const fn human(name: &'static str, roz: (i32, i32, bool), dx: [i32; 3], dsw: [u16; 2]) -> Game {
    let mut v = shifted(video(Model::I4220), dx);
    v.blit_irq = 3;
    v.buffered_sprites = true;
    Game {
        name,
        main_hz: 16_000_000,
        pages: pages(&[
            (2, Page::Vdp),
            (4, Page::RozRam),
            (5, Page::RozLine),
            (6, Page::RozCtrl),
            (14, Page::Io),
            (15, Page::Ram),
        ]),
        io: Io::Blzntrnd,
        video: v,
        vdp_level: 1,
        irq: Irq::Blank,
        sound: SoundKind::Z80,
        roz: Some(roz),
        dsw,
        ..VG420
    }
}

const MTR_A: [Page; 16] = pages(&[(4, Page::Ram), (8, Page::Io), (12, Page::Vdp)]);
const PURURUN: [Page; 16] = pages(&[(4, Page::Io), (8, Page::Ram), (12, Page::Vdp)]);
const DAITORID: [Page; 16] = pages(&[(4, Page::Vdp), (8, Page::Ram), (12, Page::Io)]);
const OPL4_A: [Page; 16] =
    pages(&[(1, Page::Vdp), (2, Page::Io), (3, Page::Matrix), (4, Page::Ymf), (15, Page::Ram)]);

/// Every board.
static GAMES: &[Game] = &[
    Game {
        name: "karatour",
        pages: pages(&[(4, Page::Io), (8, Page::Vdp), (15, Page::Ram)]),
        io: Io::Karatour,
        irq: Irq::Blank,
        dsw: [0x7F, 0xFF],
        ..VG420
    },
    Game {
        name: "ladykill",
        pages: pages(&[(4, Page::Io), (8, Page::Vdp), (15, Page::Ram)]),
        io: Io::Karatour,
        irq: Irq::Blank,
        dsw: [0x6F, 0xFF],
        ..VG420
    },
    Game {
        name: "pangpoms",
        pages: pages(&[(4, Page::Vdp), (8, Page::Io), (12, Page::Ram)]),
        gfx_bytes: true,
        dsw: [0xFF, 0xEF],
        ..VG420
    },
    Game {
        name: "skyalert",
        pages: pages(&[(4, Page::Io), (8, Page::Vdp), (12, Page::Ram)]),
        sound: SoundKind::Upd { opm: false, pin7: false },
        gfx_bytes: true,
        dsw: [0xFF, 0xFF],
        ..VG420
    },
    Game {
        name: "lastfort",
        pages: pages(&[(4, Page::Ram), (8, Page::Vdp), (12, Page::Io)]),
        sound: SoundKind::Upd { opm: false, pin7: false },
        gfx_bytes: true,
        dsw: [0xFF, 0xFF],
        ..VG420
    },
    Game {
        name: "lastfortg",
        pages: pages(&[(4, Page::Io), (8, Page::Vdp), (12, Page::Ram)]),
        io: Io::Karatour,
        irq: Irq::Blank,
        dsw: [0x6F, 0xFF],
        ..VG420
    },
    Game { name: "poitto", pages: MTR_A, io: Io::Daitorid, ..VG420 },
    Game {
        name: "dharma",
        pages: pages(&[(4, Page::Ram), (8, Page::Vdp), (12, Page::Io)]),
        unscramble: dharma,
        ..MTR5260
    },
    Game { name: "toride2g", pages: MTR_A, dsw: [0xF7FF, 0xFFFF], ..MTR5260 },
    Game { name: "gunmast", pages: PURURUN, sound: UPD_OPM, ..MTR5260 },
    Game { name: "pururun", pages: PURURUN, sound: UPD_OPM, ..MTR5260 },
    Game {
        name: "daitorid",
        main_hz: 16_000_000,
        pages: DAITORID,
        video: shifted(video(Model::I4220), [2; 3]),
        sound: UPD_OPM,
        ..MTR5260
    },
    Game {
        name: "puzzli",
        main_hz: 16_000_000,
        pages: DAITORID,
        video: shifted(video(Model::I4220), [2; 3]),
        sound: UPD_OPM,
        periodic_hz: 0,
        irq: Irq::Line,
        raster: Raster::Line,
        ..MTR5260
    },
    Game {
        name: "puzzlia",
        main_hz: 16_000_000,
        pages: PURURUN,
        video: shifted(video(Model::I4220), [2; 3]),
        sound: UPD_OPM,
        periodic_hz: 0,
        irq: Irq::Line,
        raster: Raster::Line,
        ..MTR5260
    },
    Game { name: "msgogo", pages: OPL4_A, periodic_hz: 60, dsw: [0x7FFF, 0xFFFF], ..OPL4 },
    Game { name: "daitorida", pages: OPL4_A, dsw: [0xFFFF, 0xFFFF], ..OPL4 },
    Game {
        name: "balcube",
        pages: pages(&[
            (3, Page::Ymf),
            (4, Page::Matrix),
            (5, Page::Io),
            (6, Page::Vdp),
            (15, Page::Ram),
        ]),
        dsw: [0xFFFF, 0x00FF],
        ..OPL4
    },
    Game {
        name: "bangball",
        pages: pages(&[
            (11, Page::Ymf),
            (12, Page::Matrix),
            (13, Page::Io),
            (14, Page::Vdp),
            (15, Page::Ram),
        ]),
        periodic_hz: 0,
        irq: Irq::Line,
        dsw: [0x7FFF, 0x00FF],
        ..OPL4
    },
    Game {
        name: "batlbubl",
        pages: OPL4_A,
        io: Io::Batlbubl,
        periodic_hz: 0,
        irq: Irq::Line,
        dsw: [0xFFFF, 0xFFFF],
        ..OPL4
    },
    Game {
        name: "mouja",
        main_hz: 16_000_000,
        pages: pages(&[
            (4, Page::Vdp),
            (8, Page::OkiBank),
            (12, Page::Opll),
            (13, Page::Oki),
            (15, Page::Ram),
        ]),
        io: Io::Mouja,
        video: video(Model::I4300),
        periodic_hz: 0,
        sound: SoundKind::Direct,
        dsw: [0xF7F7, 0xFFFF],
        ..VG420
    },
    Game {
        name: "vmetal",
        main_hz: 16_000_000,
        pages: pages(&[
            (1, Page::Vdp),
            (2, Page::Io),
            (3, Page::Matrix),
            (4, Page::Oki),
            (5, Page::Es),
            (15, Page::Ram),
        ]),
        io: Io::Vmetal,
        video: Config { flip_dx: [88; 3], flip_dy: [39; 3], ..video(Model::I4220) },
        vdp_level: 1,
        snd_level: 3,
        sound: SoundKind::Es8712,
        dsw: [0x00FF, 0x00FF],
        ..VG420
    },
    human("blzntrnd", (-77, -21, false), [0; 3], [0xFF0C, 0xFFFF]),
    human("gstrik2", (-77, -19, true), [0, 8, 0], [0xFCFF, 0xFFFF]),
];

/// The board of a set: its own, or its parent's.
#[must_use]
pub fn game(desc: &RomSetDesc) -> Option<&'static Game> {
    let find = |name: &str| GAMES.iter().find(|g| g.name == name);
    find(desc.shortname).or_else(|| desc.parent.and_then(find))
}
