//! A game's input ports as MAME 0.289 defines them, from a table that
//! `cabemu-dev reference ports --out DIR --tags T0,T1,...` prints: each port's value with nothing
//! pressed (its DIP switch defaults) and where each input sits.
//!
//! A line is `game`, one hexadecimal value a tag (`-` when MAME has no such port), then the
//! inputs as `TAG/MASK/IDLE/TOKEN` separated by spaces. Lines starting with `#` are comments.

use crate::{ArcadePad, FrameInput};

/// What drives an input bit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Source {
    /// A player's pad bits (player 0-3).
    Pad(usize, u16),
    /// Any player's service (credit) switch.
    Service,
    /// The cabinet's test switch.
    Test,
    /// Not driven by the pads (DIP switches, tilt, unknown): stays at its idle value.
    Idle,
}

/// One input: the port it sits in, its bits, whether it reads low when pressed, and its source.
#[derive(Clone, Copy, Debug)]
struct Field {
    port: usize,
    mask: u8,
    active_low: bool,
    source: Source,
}

/// One game's input ports.
#[derive(Clone, Debug)]
pub struct Ports {
    idle: Vec<Option<u8>>,
    fields: Vec<Field>,
}

fn source(token: &str) -> Source {
    let pad = |p: &str| p.parse::<usize>().ok().filter(|n| (1..=4).contains(n)).map(|n| n - 1);
    if let Some(n) = token.strip_prefix("COIN").and_then(pad) {
        return Source::Pad(n, ArcadePad::COIN);
    }
    if let Some(n) = token.strip_prefix("START").and_then(pad) {
        return Source::Pad(n, ArcadePad::START);
    }
    match token {
        "SERVICE1" | "SERVICE2" => return Source::Service,
        "SERVICE" => return Source::Test,
        _ => {}
    }
    let Some((player, what)) = token.strip_prefix('P').and_then(|t| t.split_once('_')) else {
        return Source::Idle;
    };
    let Some(n) = pad(player) else {
        return Source::Idle;
    };
    let bits = match what {
        "JOYSTICK_UP" => ArcadePad::UP,
        "JOYSTICK_DOWN" => ArcadePad::DOWN,
        "JOYSTICK_LEFT" => ArcadePad::LEFT,
        "JOYSTICK_RIGHT" => ArcadePad::RIGHT,
        "BUTTON1" => ArcadePad::BTN1,
        "BUTTON2" => ArcadePad::BTN2,
        "BUTTON3" => ArcadePad::BTN3,
        "BUTTON4" => ArcadePad::BTN4,
        "BUTTON5" => ArcadePad::BTN5,
        "BUTTON6" => ArcadePad::BTN6,
        "START" => ArcadePad::START,
        _ => return Source::Idle,
    };
    Source::Pad(n, bits)
}

impl Ports {
    /// `game`'s ports from `table`, whose value columns are `tags` in order; `None` when the
    /// game is not listed.
    #[must_use]
    pub fn find(table: &str, tags: &[&str], game: &str) -> Option<Self> {
        let line = table
            .lines()
            .filter(|l| !l.starts_with('#'))
            .find(|l| l.split('\t').next() == Some(game))?;
        let mut cols = line.split('\t').skip(1);
        let idle =
            tags.iter().map(|_| cols.next().and_then(|v| u8::from_str_radix(v, 16).ok())).collect();
        let fields = cols
            .next()
            .unwrap_or("")
            .split(' ')
            .filter_map(|x| {
                let mut p = x.split('/');
                let tag = p.next()?;
                let port = tags.iter().position(|t| *t == tag)?;
                let mask = u8::from_str_radix(p.next()?, 16).ok()?;
                let idle = u8::from_str_radix(p.next()?, 16).ok()?;
                Some(Field { port, mask, active_low: idle & mask != 0, source: source(p.next()?) })
            })
            .collect();
        Some(Self { idle, fields })
    }

    /// Whether MAME has the port `port` (an index into the tags).
    #[must_use]
    pub fn has(&self, port: usize) -> bool {
        self.idle.get(port).is_some_and(Option::is_some)
    }

    /// Port `port`'s value with `input` held; `0xFF` for a port MAME does not have.
    #[must_use]
    pub fn read(&self, port: usize, input: &FrameInput) -> u8 {
        let mut v = self.idle.get(port).copied().flatten().unwrap_or(0xFF);
        for f in self.fields.iter().filter(|f| f.port == port) {
            let on = match f.source {
                Source::Pad(n, bits) => input.pads[n].has(bits),
                Source::Service => input.pads.iter().any(|p| p.has(ArcadePad::SERVICE)),
                Source::Test => {
                    input.service_active || input.pads.iter().any(|p| p.has(ArcadePad::TEST))
                }
                Source::Idle => false,
            };
            if on {
                v = if f.active_low { v & !f.mask } else { v | f.mask };
            }
        }
        v
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TABLE: &str = "# test\n\
        finalb\tff\tfe\t00\t-\tDSWA/1/0/DIPSWITCH IN0/1/1/P1_JOYSTICK_UP IN0/10/10/P1_BUTTON1 IN1/4/0/COIN2\n";

    #[test]
    fn idle_values_and_pressed_inputs_follow_the_table() {
        let p = Ports::find(TABLE, &["IN0", "DSWA", "IN1", "IN2"], "finalb").unwrap();
        let mut input = FrameInput::default();
        assert_eq!(p.read(0, &input), 0xFF);
        assert_eq!(p.read(1, &input), 0xFE);
        assert!(!p.has(3));
        input.pads[0] = ArcadePad(ArcadePad::UP | ArcadePad::BTN1);
        input.pads[1] = ArcadePad(ArcadePad::COIN);
        assert_eq!(p.read(0, &input), 0xEE);
        assert_eq!(p.read(2, &input), 0x04);
        assert!(Ports::find(TABLE, &["IN0"], "dondokod").is_none());
    }
}
