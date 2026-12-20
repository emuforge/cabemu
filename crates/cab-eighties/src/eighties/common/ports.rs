//! Each game's input ports, switches and controls, from a table of what MAME 0.289 defines.

use forge_state::{StateIo, Stateful};

use crate::{ArcadePad, Difficulty, DriverConfig, FrameInput};

const TABLE: &str = include_str!("input_ports.tsv");

/// How far a stick is pushed before it counts as a switch.
const FAR: i16 = 12_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Held {
    /// A player's pad bits.
    Pad(usize, u16),
    /// A player's direction, of a stick with that many ways.
    Stick(usize, u16, u8),
    /// A player's right stick, or the four face buttons by their place.
    Right(usize, u16),
    Service,
    Test,
}

#[derive(Clone, Copy, Debug)]
struct Field {
    port: usize,
    mask: u16,
    /// The bits when nothing holds it.
    idle: u16,
    held: Held,
    /// For how many frames it counts as held, when it gives a pulse, and how many it has been held.
    pulse: Option<u8>,
    age: u8,
}

/// Bits of a port that a switch sets, and to what.
#[derive(Clone, Debug)]
struct Switch {
    port: usize,
    mask: u16,
    values: Vec<u16>,
}

/// A game's ports.
#[derive(Clone, Debug)]
pub struct Ports {
    idle: Vec<u16>,
    now: Vec<u16>,
    fields: Vec<Field>,
    /// The banks of DIP switches, the first and second of which a player can set.
    banks: Vec<Option<usize>>,
    free: Option<Switch>,
    test: Option<Switch>,
    difficulty: Option<Switch>,
    /// Each player's four-way stick: what was held and which way it counts.
    four: [[u16; 2]; 4],
}

impl Ports {
    /// `game`'s ports named `tags`, in that order.
    #[must_use]
    pub fn find(game: &str, tags: &[&str]) -> Option<Self> {
        let line = TABLE.lines().find(|l| l.split('\t').next() == Some(game))?;
        let mut columns = line.split('\t').skip(1);
        let port = |tag: &str| tags.iter().position(|t| *t == tag);
        let hex = |v: &str| u16::from_str_radix(v, 16).ok();
        let mut idle = vec![0xFFFF; tags.len()];
        for p in columns.next()?.split(' ') {
            let (tag, v) = p.split_once('=')?;
            if let Some(i) = port(tag) {
                idle[i] = hex(v)?;
            }
        }
        let field = |f: &str| {
            let mut p = f.split('/');
            let port = port(p.next()?)?;
            let (mask, idle, token) = (hex(p.next()?)?, hex(p.next()?)?, p.next()?);
            let last = p.next().unwrap_or("");
            let ways = last.parse().unwrap_or(8);
            let pulse = last.strip_prefix('~').and_then(|n| n.parse().ok());
            Some(Field { port, mask, idle, held: held(token, ways)?, pulse, age: 0 })
        };
        let fields = columns.next()?.split(' ').filter_map(field).collect();
        let mut out = Self {
            now: idle.clone(),
            idle,
            fields,
            banks: Vec::new(),
            free: None,
            test: None,
            difficulty: None,
            four: [[0; 2]; 4],
        };
        for s in columns.next().unwrap_or("").split(' ') {
            let Some((kind, v)) = s.split_once('=') else { continue };
            if kind == "dips" {
                out.banks = v.split(',').map(port).collect();
                continue;
            }
            let mut p = v.split('/');
            let Some(i) = p.next().and_then(port) else { continue };
            let switch = Some(Switch {
                port: i,
                mask: hex(p.next()?)?,
                values: p.next()?.split(',').filter_map(hex).collect(),
            });
            match kind {
                "free" => out.free = switch,
                "test" => out.test = switch,
                _ => out.difficulty = switch,
            }
        }
        Some(out)
    }

    /// The ports with `input` held and the switches as `config` wants them.
    pub fn read(&mut self, input: &FrameInput, config: &DriverConfig) -> &[u16] {
        self.now.copy_from_slice(&self.idle);
        let banks = [(input.dip_a, config.dip_a), (input.dip_b, config.dip_b)];
        for (&port, (live, set)) in self.banks.iter().zip(banks) {
            let v = if live == 0 { set } else { live };
            if let Some(port) = port
                && v != 0
            {
                self.now[port] = u16::from(v);
            }
        }
        let mut set = |s: &Option<Switch>, level: usize| {
            if let Some(s) = s
                && let Some(v) = s.values.get(level.min(s.values.len().saturating_sub(1)))
            {
                self.now[s.port] = self.now[s.port] & !s.mask | v;
            }
        };
        if config.free_play {
            set(&self.free, 0);
        }
        if input.service_active {
            set(&self.test, 0);
        }
        let levels = self.difficulty.as_ref().map_or(0, |d| d.values.len());
        match config.difficulty {
            Difficulty::Default => {}
            Difficulty::Easiest => set(&self.difficulty, 0),
            Difficulty::Easy => set(&self.difficulty, usize::from(levels > 4)),
            Difficulty::Normal => set(&self.difficulty, levels.saturating_sub(1) / 2),
            Difficulty::Hard => set(&self.difficulty, levels.saturating_sub(2)),
            Difficulty::Hardest => set(&self.difficulty, levels),
        }
        let sticks: [u16; 4] = std::array::from_fn(|p| {
            let d = input.pads[p].0 & 0x0F | directions(input.axes[p][0], input.axes[p][1]);
            let [before, way] = &mut self.four[p];
            if d != *before {
                *way = one_way(d, *before, *way);
                *before = d;
            }
            d
        });
        for f in &mut self.fields {
            let mut on = match f.held {
                Held::Pad(p, bits) => input.pads[p].has(bits),
                Held::Stick(p, bit, 4) => self.four[p][1] & bit != 0,
                Held::Stick(p, bit, _) => sticks[p] & bit != 0,
                Held::Right(p, bit) => right_stick(input, p) & bit != 0,
                Held::Service => input.pads[0].has(ArcadePad::SERVICE),
                Held::Test => input.service_active,
            };
            if let Some(frames) = f.pulse {
                f.age = if on { f.age.saturating_add(1) } else { 0 };
                on &= f.age <= frames;
            }
            if on {
                self.now[f.port] = self.now[f.port] & !f.mask | !f.idle & f.mask;
            }
        }
        &self.now
    }
}

impl Stateful for Ports {
    fn state(&mut self, io: &mut StateIo) {
        for p in &mut self.four {
            p.state(io);
        }
        for f in self.fields.iter_mut().filter(|f| f.pulse.is_some()) {
            f.age.state(io);
        }
    }
}

/// The directions of a stick, as [`ArcadePad`] bits.
#[must_use]
pub fn directions(x: i16, y: i16) -> u16 {
    let bit = |on, bit| if on { bit } else { 0 };
    bit(y > FAR, ArcadePad::UP)
        | bit(y < -FAR, ArcadePad::DOWN)
        | bit(x < -FAR, ArcadePad::LEFT)
        | bit(x > FAR, ArcadePad::RIGHT)
}

/// The right stick's directions; without one, the face buttons by their place.
fn right_stick(input: &FrameInput, p: usize) -> u16 {
    let bit = |button, bit| if input.pads[p].has(button) { bit } else { 0 };
    directions(input.axes[p][2], input.axes[p][3])
        | bit(ArcadePad::BTN4, ArcadePad::UP)
        | bit(ArcadePad::BTN1, ArcadePad::DOWN)
        | bit(ArcadePad::BTN3, ArcadePad::LEFT)
        | bit(ArcadePad::BTN2, ArcadePad::RIGHT)
}

/// The one way a four-way stick has when `now` is held: on a diagonal, the direction that came
/// last, and after a diagonal, the one that is left.
fn one_way(now: u16, before: u16, way: u16) -> u16 {
    const ACROSS: u16 = ArcadePad::LEFT | ArcadePad::RIGHT;
    if now & ACROSS == 0 || now & !ACROSS == 0 {
        return now;
    }
    let new = now & !before;
    if new != 0 && new & ACROSS == 0 || new != 0 && new & !ACROSS == 0 {
        new
    } else if way & now != 0 {
        way & now
    } else {
        now & ACROSS
    }
}

fn held(token: &str, ways: u8) -> Option<Held> {
    let player = |s: &str| s.parse::<usize>().ok().filter(|n| (1..=4).contains(n)).map(|n| n - 1);
    if let Some(p) = token.strip_prefix("START") {
        return Some(Held::Pad(player(p)?, ArcadePad::START));
    }
    if let Some(p) = token.strip_prefix("COIN") {
        return Some(Held::Pad(player(p)?, ArcadePad::COIN));
    }
    match token {
        "SERVICE1" => return Some(Held::Service),
        "SERVICE" => return Some(Held::Test),
        _ => {}
    }
    let (p, what) = token.strip_prefix('P')?.split_once('_')?;
    let p = player(p)?;
    if let Some(n) = what.strip_prefix("BUTTON") {
        let n: u16 = n.parse().ok().filter(|n| (1..=6).contains(n))?;
        return Some(Held::Pad(p, ArcadePad::BTN1 << (n - 1)));
    }
    let (stick, way) = what.split_once('_')?;
    let bit = match way {
        "UP" => ArcadePad::UP,
        "DOWN" => ArcadePad::DOWN,
        "LEFT" => ArcadePad::LEFT,
        "RIGHT" => ArcadePad::RIGHT,
        _ => return None,
    };
    match stick {
        "JOYSTICK" | "JOYSTICKLEFT" => Some(Held::Stick(p, bit, ways)),
        "JOYSTICKRIGHT" => Some(Held::Right(p, bit)),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_line_of_the_table_is_read_whole() {
        for line in TABLE.lines().filter(|l| !l.starts_with('#')) {
            let c: Vec<_> = line.split('\t').collect();
            let tags: Vec<_> = c[1].split(' ').filter_map(|p| p.split('=').next()).collect();
            let p = Ports::find(c[0], &tags).unwrap_or_else(|| panic!("{}", c[0]));
            assert!(p.fields.iter().any(|f| f.held == Held::Pad(0, ArcadePad::COIN)), "{}", c[0]);
            for f in &p.fields {
                assert_eq!(p.idle[f.port] & f.mask, f.idle, "{}", c[0]);
            }
        }
    }

    #[test]
    fn a_held_switch_flips_its_bit_and_settings_set_theirs() {
        let mut p = Ports::find("kikikai", &["IN1", "IN3", "DSW1"]).unwrap();
        let config = DriverConfig::default();
        let mut input = FrameInput::default();
        assert_eq!(p.read(&input, &config), [0xFF, 0xFF, 0x7F]);
        input.pads[0] = ArcadePad(ArcadePad::BTN1 | ArcadePad::START);
        input.axes[0] = [30_000, 30_000, 0, 0];
        let hard = DriverConfig { difficulty: Difficulty::Hardest, ..config };
        assert_eq!(p.read(&input, &hard), [0xFF & !0x19, 0xF7, 0x7C]);
        input.dip_b = 0x0F;
        assert_eq!(p.read(&input, &config)[2], 0x0F);
    }

    #[test]
    fn a_coin_that_gives_a_pulse_ends_by_itself() {
        let mut p = Ports::find("ppking", &["SYSTEM"]).unwrap();
        let mut input = FrameInput::default();
        input.pads[0] = ArcadePad(ArcadePad::COIN);
        let config = DriverConfig::default();
        let mut read = |input: &FrameInput| p.read(input, &config)[0];
        assert_eq!([0; 4].map(|_: i32| read(&input)), [0x80, 0x80, 0, 0]);
        assert_eq!(read(&FrameInput::default()), 0);
        assert_eq!(read(&input), 0x80);
    }

    #[test]
    fn each_stick_alone_moves_its_own_half_of_libble_rabble() {
        let mut p = Ports::find("liblrabl", &["P1_LEFT", "P1_RIGHT"]).unwrap();
        let config = DriverConfig::default();
        let mut read = |axes| {
            let mut input = FrameInput::default();
            input.axes[0] = axes;
            <[u16; 2]>::try_from(p.read(&input, &config)).unwrap()
        };
        let far = 32_767;
        assert_eq!(read([0; 4]), [15, 15]);
        // Up, right, down and left are bits 0 to 3, low when held.
        let ways = [([0, far], 14), ([far, 0], 13), ([0, -far], 11), ([-far, 0], 7)];
        for ([x, y], bits) in ways {
            assert_eq!(read([x, y, 0, 0]), [bits, 15]);
            assert_eq!(read([0, 0, x, y]), [15, bits]);
        }
    }

    #[test]
    fn a_four_way_stick_goes_the_way_that_came_last() {
        use ArcadePad as P;
        assert_eq!(one_way(P::UP, 0, 0), P::UP);
        assert_eq!(one_way(P::UP | P::LEFT, P::UP, P::UP), P::LEFT);
        assert_eq!(one_way(P::UP, P::UP | P::LEFT, P::LEFT), P::UP);
        assert_eq!(one_way(P::UP | P::LEFT, 0, 0), P::LEFT);
    }
}
