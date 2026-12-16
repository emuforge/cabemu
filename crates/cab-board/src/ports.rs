//! A game's input ports as MAME defines them, from a table a board keeps: each port's value
//! with nothing pressed (its DIP switch defaults) and where each input sits.
//!
//! A table is tab-separated text, one game a line (lines starting `#` are comments): the
//! game's name, then each port's idle value in hexadecimal (`-` where the game has no such
//! port), then its inputs separated by spaces as `PORT/MASK/IDLE/TOKEN`, as
//! `cabemu-dev reference ports --tags ...` prints them. `PORT` is the port's tag and `TOKEN`
//! MAME's name for the input (`P1_JOYSTICK_UP`, `START1`, `COIN1`...).

use crate::{ArcadePad, FrameInput};

/// One game's ports.
#[derive(Clone, Debug)]
pub struct Ports {
    /// Each port's value with nothing pressed.
    pub idle: Vec<u8>,
    inputs: Vec<(usize, u8, bool, Held)>,
}

/// What holds an input down.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Held {
    Pad(usize, u16),
    Service,
    Never,
}

impl Ports {
    /// `game`'s line of `table`, for the ports named `tags` (in that order, as the table's
    /// columns are). `None` when the game has no line or no `COIN1` input.
    #[must_use]
    pub fn find(table: &str, game: &str, tags: &[&str]) -> Option<Self> {
        let line = table
            .lines()
            .filter(|l| !l.starts_with('#'))
            .find(|l| l.split('\t').next() == Some(game))?;
        let mut f = line.split('\t').skip(1);
        let idle = tags
            .iter()
            .map(|_| f.next().and_then(|v| u8::from_str_radix(v, 16).ok()).unwrap_or(0xFF))
            .collect();
        let inputs: Vec<_> = f
            .next()
            .unwrap_or("")
            .split(' ')
            .filter_map(|x| {
                let mut p = x.split('/');
                let tag = p.next()?;
                let port = tags.iter().position(|t| *t == tag)?;
                let mask = u8::from_str_radix(p.next()?, 16).ok()?;
                let idle = u8::from_str_radix(p.next()?, 16).ok()?;
                Some((port, mask, idle & mask != 0, held(p.next()?)))
            })
            .collect();
        inputs.iter().any(|i| i.3 == Held::Pad(0, ArcadePad::COIN)).then_some(Self { idle, inputs })
    }

    /// Each port's value with `input` held.
    #[must_use]
    pub fn read(&self, input: &FrameInput) -> Vec<u8> {
        let mut ports = self.idle.clone();
        for &(port, mask, active_low, h) in &self.inputs {
            let on = match h {
                Held::Pad(p, bit) => input.pads[p].has(bit),
                Held::Service => input.service_active || input.pads[0].has(ArcadePad::SERVICE),
                Held::Never => false,
            };
            if on {
                if active_low {
                    ports[port] &= !mask;
                } else {
                    ports[port] |= mask;
                }
            }
        }
        ports
    }
}

/// The player and button behind MAME's `token`; the left stick of a twin-stick pair is the
/// pad's stick, and other inputs are never held.
fn held(token: &str) -> Held {
    let bit = |name: &str| {
        Some(match name {
            "JOYSTICK_UP" | "JOYSTICKLEFT_UP" => ArcadePad::UP,
            "JOYSTICK_DOWN" | "JOYSTICKLEFT_DOWN" => ArcadePad::DOWN,
            "JOYSTICK_LEFT" | "JOYSTICKLEFT_LEFT" => ArcadePad::LEFT,
            "JOYSTICK_RIGHT" | "JOYSTICKLEFT_RIGHT" => ArcadePad::RIGHT,
            "BUTTON1" => ArcadePad::BTN1,
            "BUTTON2" => ArcadePad::BTN2,
            "BUTTON3" => ArcadePad::BTN3,
            "BUTTON4" => ArcadePad::BTN4,
            "BUTTON5" => ArcadePad::BTN5,
            "BUTTON6" => ArcadePad::BTN6,
            _ => return None,
        })
    };
    let player = |c: char| c.to_digit(10).map(|d| d as usize).filter(|&d| (1..=4).contains(&d));
    match token {
        "SERVICE" | "SERVICE1" => Held::Service,
        _ => {
            if let Some(rest) = token.strip_prefix("START") {
                return rest
                    .chars()
                    .next()
                    .and_then(player)
                    .map_or(Held::Never, |p| Held::Pad(p - 1, ArcadePad::START));
            }
            if let Some(rest) = token.strip_prefix("COIN") {
                return rest
                    .chars()
                    .next()
                    .and_then(player)
                    .map_or(Held::Never, |p| Held::Pad(p - 1, ArcadePad::COIN));
            }
            let Some((p, name)) = token.strip_prefix('P').and_then(|t| t.split_once('_')) else {
                return Held::Never;
            };
            match (p.chars().next().and_then(player), bit(name)) {
                (Some(p), Some(b)) => Held::Pad(p - 1, b),
                _ => Held::Never,
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TABLE: &str = "# comment\n\
        game\tff\t7f\t-\tIN0/1/1/P1_JOYSTICK_UP IN0/80/80/COIN1 IN1/20/0/START2 IN1/4/4/SERVICE1\n";

    #[test]
    fn idle_values_and_held_inputs() {
        let p = Ports::find(TABLE, "game", &["IN0", "IN1", "DSW"]).unwrap();
        assert_eq!(p.idle, vec![0xFF, 0x7F, 0xFF]);
        let mut input = FrameInput::default();
        input.pads[0] = ArcadePad(ArcadePad::UP | ArcadePad::COIN);
        input.pads[1] = ArcadePad(ArcadePad::START);
        assert_eq!(p.read(&input), vec![0x7E, 0x7F | 0x20, 0xFF]);
        input.service_active = true;
        assert_eq!(p.read(&input)[1], 0x7B | 0x20);
        assert!(Ports::find(TABLE, "other", &["IN0"]).is_none());
    }
}
