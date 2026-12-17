//! Vic Dual machines as MAME 0.289's `sega/vicdual.cpp` builds them: where ROM and RAM sit, how
//! the I/O ports are decoded, what a write to them does, and each game's input ports.

use crate::{ArcadePad, FrameInput};

/// Main CPU clock: 15.46848 MHz / 8.
pub(super) const CPU_HZ: u64 = 1_933_560;
/// CPU cycles a scan line: 328 pixels at 15.46848 MHz / 3.
pub(super) const LINE: u64 = 123;
/// Lines a frame (`VICDUAL_VTOTAL`).
pub(super) const LINES: u64 = 262;
/// The first line of vertical blank (`VICDUAL_VBSTART`), where each frame starts.
const VBSTART: u64 = 224;

/// How a board selects its input ports on a read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Reads {
    /// Logic gates, no decoder: each set address bit ANDs in IN0, IN1, IN2 in turn.
    Gates([u8; 3]),
    /// Decoded: the port's two low address bits pick IN0-IN3.
    Decoded,
}

/// One Vic Dual machine configuration.
#[derive(Clone, Copy, Debug)]
pub(super) struct Machine {
    /// ROM reads below 0x8000 are `address & rom_mask`.
    pub rom_mask: u16,
    /// Reads from here up to 0x7FFF are unmapped.
    pub rom_top: u16,
    /// Where video RAM, work RAM and character RAM start (each 4 KiB mirrored up to 0xFFFF).
    pub ram_base: u16,
    /// Safari's 4 KiB of extra work RAM at 0x8000, mirrored to 0xBFFF.
    pub safari_ram: bool,
    /// Tranquilizer Gun's protection at 0x4000-0x7FFF.
    pub tranqgun_prot: bool,
    /// Samurai's protection latch, written through the ROM's addresses.
    pub samurai_prot: bool,
    /// An 8080 runs the board instead of the Z80.
    pub i8080: bool,
    /// The I/O address bits decoded.
    pub io_mask: u8,
    /// How reads select the input ports.
    pub reads: Reads,
    /// The write address bit that asserts coin status.
    pub coin: u8,
    /// The write address bit that sets the palette bank, and the bits it inverts.
    pub palette: (u8, u8),
    /// The write address bit that drives Head On's sound board.
    pub headon_audio: u8,
    /// Carnival's two sound ports (address bits 0 and 1).
    pub carnival: bool,
}

const BASE: Machine = Machine {
    rom_mask: 0x3FFF,
    rom_top: 0x8000,
    ram_base: 0x8000,
    safari_ram: false,
    tranqgun_prot: false,
    samurai_prot: false,
    i8080: false,
    io_mask: 0x7F,
    reads: Reads::Decoded,
    coin: 0x08,
    palette: (0x40, 0),
    headon_audio: 0,
    carnival: false,
};

const GATES2: Reads = Reads::Gates([0x01, 0x08, 0]);
const GATES3: Reads = Reads::Gates([0x01, 0x04, 0x08]);

/// The machine named by MAME's game list.
pub(super) fn machine(name: &str) -> Machine {
    let headon_map = Machine { rom_mask: 0x1FFF, ram_base: 0xC000, ..BASE };
    let gates = |reads, io_mask| Machine { io_mask, reads, coin: 0x01, palette: (0, 0), ..BASE };
    match name {
        "depthch" => Machine { i8080: true, ..gates(GATES2, 0x0F) },
        "frogs" => Machine { headon_audio: 0x02, ..gates(GATES2, 0x0F) },
        "safari" => {
            Machine { rom_top: 0x4000, ram_base: 0xC000, safari_ram: true, ..gates(GATES2, 0x0F) }
        }
        "headon" | "headons" => {
            Machine { headon_audio: 0x02, ..headon_map_gates(headon_map, GATES2, 0x0F) }
        }
        "sspaceat" => Machine { headon_audio: 0x02, ..headon_map_gates(headon_map, GATES3, 0x0F) },
        "headon2" | "headon2bw" => Machine {
            headon_audio: 0x02,
            palette: (0, 3),
            ..headon_map_gates(headon_map, GATES3, 0x1F)
        },
        "digger" => Machine { palette: (0x04, 0), ..headon_map_gates(headon_map, GATES3, 0x1F) },
        "invinco" => Machine { ram_base: 0xC000, palette: (0x04, 0), ..gates(GATES3, 0x0F) },
        "nsub" => Machine { ram_base: 0xC000, palette: (0x04, 0), ..gates(GATES2, 0x0F) },
        "nsubc" => Machine { ram_base: 0xC000, io_mask: 0x0F, palette: (0x02, 0), ..BASE },
        "invho2" | "sspacaho" => Machine { headon_audio: 0x01, ..BASE },
        "headonn" => Machine { headon_audio: 0x01, palette: (0x02, 0x01), ..BASE },
        "carhntds" => Machine { rom_mask: 0x7FFF, ..BASE },
        "carnival" | "carnivalb" => Machine { carnival: true, ..BASE },
        "carnivalh" => Machine { headon_audio: 0x02, ..gates(GATES2, 0x0F) },
        "tranqgun" | "brdrlinet" => Machine {
            rom_top: 0x4000,
            tranqgun_prot: true,
            io_mask: 0x0F,
            palette: (0x02, 0),
            headon_audio: 0x01,
            ..BASE
        },
        "brdrline" => Machine { io_mask: 0x0F, palette: (0x02, 0), headon_audio: 0x01, ..BASE },
        "heiankyo" => Machine { io_mask: 0x0F, palette: (0, 0), ..BASE },
        "samurai" => Machine { samurai_prot: true, palette: (0x02, 0), ..BASE },
        // invds, spacetrk, pulsar, alphaho and the dual-game boards.
        _ => BASE,
    }
}

fn headon_map_gates(map: Machine, reads: Reads, io_mask: u8) -> Machine {
    Machine { io_mask, reads, coin: 0x01, palette: (0, 0), ..map }
}

/// A signal the board wires to an input bit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Signal {
    /// Bit 6 of the vertical counter.
    V64,
    /// Neither blank: the counter above line 224 and the beam inside the 256 visible pixels.
    Cblank,
    /// The counter above line 224.
    Vblank,
    /// The 500 Hz timer.
    Timer,
    /// Coin status, active high.
    Coin,
    /// Coin status, active low.
    CoinLow,
    /// A lives setting spread over several ports: `FAKE_LIVES.(param >> 8)` & low byte, clear.
    Lives(u16),
    /// Samurai's protection answer, bit `n`.
    Samurai(u8),
}

/// The custom bits of an input port set: (port, bit, signal).
pub(super) fn signals(ports: &str) -> &'static [(usize, u8, Signal)] {
    use Signal::{Cblank, Coin, CoinLow, Lives, Samurai, Timer, V64, Vblank};
    match ports {
        "depthch" | "safari" | "frogs" | "headon" | "headons" | "startrks" | "headonmz"
        | "supcrash" | "hocrash" | "colision" => &[(1, 0x01, V64), (1, 0x80, Coin)],
        "sspaceat" => &[(2, 0x01, Timer), (2, 0x80, Coin)],
        "headon2" => &[(2, 0x80, Coin)],
        "digger" => &[(2, 0x01, Cblank), (2, 0x80, Coin)],
        "invinco" => &[(2, 0x01, Cblank), (2, 0x80, Coin)],
        "nsub" => &[(1, 0x01, Cblank), (1, 0x80, Coin)],
        "invds" => &[
            (0, 0x04, Lives(0x001)),
            (1, 0x04, Lives(0x002)),
            (1, 0x08, Cblank),
            (2, 0x04, Lives(0x101)),
            (2, 0x08, Timer),
            (3, 0x04, Lives(0x101)),
            (3, 0x08, Coin),
        ],
        "invho2" => &[
            (0, 0x04, Lives(0x001)),
            (1, 0x04, Lives(0x001)),
            (1, 0x08, Cblank),
            (2, 0x04, Lives(0x101)),
            (2, 0x08, Timer),
            (3, 0x04, Lives(0x101)),
            (3, 0x08, Coin),
        ],
        "carhntds" => &[
            (0, 0x04, Lives(0x001)),
            (1, 0x04, Lives(0x002)),
            (1, 0x08, Cblank),
            (2, 0x04, Lives(0x101)),
            (2, 0x08, Timer),
            (3, 0x04, Lives(0x102)),
            (3, 0x08, Coin),
        ],
        "sspacaho" | "pulsar" | "alphaho" => &[
            (0, 0x04, Lives(0x001)),
            (1, 0x04, Lives(0x002)),
            (1, 0x08, Cblank),
            (2, 0x08, Timer),
            (3, 0x08, Coin),
        ],
        "tranqgun" => &[(1, 0x08, Vblank), (2, 0x08, Timer), (3, 0x08, Coin)],
        "spacetrk" | "carnival" | "heiankyo" => {
            &[(1, 0x08, Cblank), (2, 0x08, Timer), (3, 0x08, Coin)]
        }
        "brdrline" => &[
            (0, 0x04, Lives(0x001)),
            (1, 0x04, Lives(0x002)),
            (1, 0x08, Vblank),
            (2, 0x04, Lives(0x004)),
            (2, 0x08, V64),
            (3, 0x08, CoinLow),
        ],
        "samurai" => &[
            (1, 0x02, Samurai(1)),
            (1, 0x08, Cblank),
            (2, 0x02, Samurai(2)),
            (2, 0x08, Timer),
            (3, 0x02, Samurai(3)),
            (3, 0x08, Coin),
        ],
        _ => &[],
    }
}

/// The beam's state at `cycle`, counted from power on, where MAME's screen starts at VBLANK.
pub(super) fn beam(cycle: u64) -> (bool, bool, bool) {
    let in_frame = cycle % (LINE * LINES);
    let line = in_frame / LINE;
    let hpos = (in_frame % LINE) * 8 / 3;
    let vpos = (VBSTART + line) % LINES;
    // The vertical counter steps at the end of horizontal sync (`get_vcounter`).
    let v = if hpos >= 0x130 { (vpos + 1) % LINES } else { vpos };
    let vblank_comp = v < VBSTART;
    (v & 0x40 != 0, vblank_comp, vblank_comp && hpos < 0x100)
}

/// The 500 Hz timer at `cycle` (`timer_value_r`: the machine's time in 1/500 s, odd or even).
pub(super) fn timer(cycle: u64) -> bool {
    (cycle * 500 / CPU_HZ) & 1 != 0
}

/// A port set: idle values of IN0-IN3 and FAKE_LIVES.0-1, and where each input sits.
pub(super) struct Layout {
    pub idle: [u8; 4],
    pub lives: [u8; 2],
    fields: Vec<(usize, u8, bool, String)>,
}

/// The port set `ports` from `vicdual_ports.tsv`, its signal bits cleared.
pub(super) fn layout(ports: &str) -> Option<Layout> {
    include_str!("vicdual_ports.tsv").lines().filter(|l| !l.starts_with('#')).find_map(|l| {
        let mut f = l.split('\t');
        if f.next()? != ports {
            return None;
        }
        // An absent port reads as 0xFF; an absent FAKE_LIVES as 0 (`read_safe(0)`).
        let mut vals = [0xFF, 0xFF, 0xFF, 0xFF, 0, 0];
        for v in &mut vals {
            *v = u8::from_str_radix(f.next()?, 16).unwrap_or(*v);
        }
        let mut idle = [vals[0], vals[1], vals[2], vals[3]];
        for &(port, bit, _) in signals(ports) {
            idle[port] &= !bit;
        }
        let fields = f
            .next()
            .unwrap_or("")
            .split(' ')
            .filter_map(|x| {
                let mut p = x.split('/');
                let port =
                    p.next()?.strip_prefix("IN")?.parse::<usize>().ok().filter(|&n| n < 4)?;
                let mask = u8::from_str_radix(p.next()?, 16).ok()?;
                let def = u8::from_str_radix(p.next()?, 16).ok()?;
                Some((port, mask, def & mask != 0, p.next()?.to_string()))
            })
            .collect();
        Some(Layout { idle, lives: [vals[4], vals[5]], fields })
    })
}

impl Layout {
    /// IN0-IN3 with `input` held, before the signal bits.
    pub fn ports(&self, input: &FrameInput) -> [u8; 4] {
        let (p1, p2) = (input.pads[0], input.pads[1]);
        let held = |tok: &str| {
            let (pad, rest) = match tok.split_once('_') {
                Some(("P1", r)) => (p1, r),
                Some(("P2", r)) => (p2, r),
                _ => {
                    return match tok {
                        "START1" => p1.has(ArcadePad::START),
                        "START2" => p2.has(ArcadePad::START),
                        _ => false,
                    };
                }
            };
            let bit = match rest {
                "JOYSTICK_UP" => ArcadePad::UP,
                "JOYSTICK_DOWN" => ArcadePad::DOWN,
                "JOYSTICK_LEFT" => ArcadePad::LEFT,
                "JOYSTICK_RIGHT" => ArcadePad::RIGHT,
                "BUTTON1" => ArcadePad::BTN1,
                "BUTTON2" => ArcadePad::BTN2,
                "BUTTON3" => ArcadePad::BTN3,
                _ => return false,
            };
            pad.has(bit)
        };
        let mut ports = self.idle;
        for (port, mask, active_low, tok) in &self.fields {
            if held(tok) {
                if *active_low {
                    ports[*port] &= !mask;
                } else {
                    ports[*port] |= mask;
                }
            }
        }
        ports
    }
}

/// Each Vic Dual set's machine and input port set, from MAME 0.289's game list.
pub(super) fn game(name: &str) -> Option<(&'static str, &'static str)> {
    Some(match name {
        "safari" => ("safari", "safari"),
        "safaria" => ("safari", "safari"),
        "frogs" => ("frogs", "frogs"),
        "sspaceat" => ("sspaceat", "sspaceat"),
        "sspaceat2" => ("sspaceat", "sspaceat"),
        "sspaceat3" => ("sspaceat", "sspaceat"),
        "sspaceatc" => ("sspaceat", "sspaceat"),
        "sspacaho" => ("sspacaho", "sspacaho"),
        "headon" => ("headon", "headon"),
        "headon1" => ("headon", "headon"),
        "headonn" => ("headonn", "headonn"),
        "headons" => ("headons", "headons"),
        "headonsa" => ("headons", "headonsa"),
        "headonmz" => ("headon", "headonmz"),
        "supcrash" => ("headons", "supcrash"),
        "hocrash" => ("headons", "hocrash"),
        "bumba" => ("headons", "headons"),
        "colision" => ("headons", "colision"),
        "headon2" => ("headon2", "headon2"),
        "headon2s" => ("headon2bw", "headon2s"),
        "headon2sl" => ("headonn", "headon2sl"),
        "car2" => ("headon2bw", "car2"),
        "invho2" => ("invho2", "invho2"),
        "invho2a" => ("invho2", "invho2"),
        "nsub" => ("nsub", "nsub"),
        "nsubc" => ("nsubc", "nsubc"),
        "samurai" => ("samurai", "samurai"),
        "samuraij" => ("samurai", "samurai"),
        "invinco" => ("invinco", "invinco"),
        "invcarht" => ("carhntds", "carhntds"),
        "invds" => ("invds", "invds"),
        "deepscch" => ("carhntds", "deepscch"),
        "carhntds" => ("carhntds", "carhntds"),
        "tranqgun" => ("tranqgun", "tranqgun"),
        "spacetrk" => ("spacetrk", "spacetrk"),
        "spacetrkc" => ("spacetrk", "spacetrkc"),
        "carnival" => ("carnival", "carnival"),
        "carnivalb" => ("carnivalb", "carnival"),
        "carnivalc" => ("carnival", "carnivalc"),
        "carnivalca" => ("carnival", "carnivalc"),
        "carnivalh" => ("carnivalh", "carnivalh"),
        "carnivalha" => ("carnivalh", "carnivalh"),
        "carnivalmm" => ("carnival", "carnival"),
        "verbena" => ("carnival", "carnival"),
        "brdrline" => ("brdrline", "brdrline"),
        "starrkr" => ("brdrline", "starrkr"),
        "brdrlins" => ("brdrline", "brdrline"),
        "brdrlinb" => ("brdrline", "brdrline"),
        "brdrlinet" => ("brdrlinet", "brdrline"),
        "nostromo" => ("headons", "startrks"),
        "startrks" => ("headons", "startrks"),
        "digger" => ("digger", "digger"),
        "pulsar" => ("pulsar", "pulsar"),
        "heiankyo" => ("heiankyo", "heiankyo"),
        "alphaho" => ("alphaho", "alphaho"),
        "alphahob" => ("alphaho", "alphahob"),
        "wantsega" => ("carhntds", "wantsega"),
        "depthch" | "depthcho" | "subhunt" => ("depthch", "depthch"),
        _ => return None,
    })
}
