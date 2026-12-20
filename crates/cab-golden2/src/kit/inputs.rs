//! A set's input ports: [`crate::ports`] with the switches that the core's settings move.
//!
//! A table's line has one more column than [`crate::ports`] reads, with `F/PORT/MASK/VALUE` for
//! the switches that give free play, `D/PORT/MASK/VALUES` for the difficulty, easiest first, and `W`
//! for a joystick of four ways.
//! The settings' two DIP banks replace the first two ports that have switches, when not zero.

use cab_rom::RomSetDesc;
use forge_state::{StateIo, Stateful};

use crate::ports::Ports;
use crate::{ArcadePad, Difficulty, DriverConfig, FrameInput};

/// A set's ports and switches.
pub struct Inputs {
    ports: Ports,
    /// Each port's value before any setting.
    factory: Vec<u8>,
    /// The bits of each port that are switches.
    switches: Vec<u8>,
    free: Vec<(usize, u8, u8)>,
    difficulty: Option<(usize, u8, Vec<u8>)>,
    /// The stick stands for the D-pad.
    stick: bool,
    /// The joysticks have four ways.
    four: bool,
    /// Each pad's ways in the last frame, as they were held and as the game saw them.
    ways: [[u16; 2]; 4],
}

const WAYS: u16 = ArcadePad::LEFT | ArcadePad::RIGHT | ArcadePad::UP | ArcadePad::DOWN;
const ACROSS: u16 = ArcadePad::LEFT | ArcadePad::RIGHT;

impl Inputs {
    /// The ports of `desc`'s line in `table`, or of its parent's.
    ///
    /// # Errors
    /// When there is no line.
    pub fn new(table: &str, tags: &[&str], desc: &RomSetDesc) -> Result<Self, String> {
        let name = [Some(desc.shortname), desc.parent]
            .into_iter()
            .flatten()
            .find(|n| table.lines().any(|l| l.split('\t').next() == Some(n)))
            .ok_or_else(|| format!("{}: no input ports", desc.shortname))?;
        let ports = Ports::find(table, name, tags)
            .ok_or_else(|| format!("{}: no coin switch in its ports", desc.shortname))?;
        let line = table.lines().find(|l| l.split('\t').next() == Some(name)).unwrap_or("");
        let mut columns = line.split('\t').skip(1 + tags.len());
        let mut switches = vec![0; tags.len()];
        for x in columns.next().unwrap_or("").split(' ').filter(|x| x.ends_with("/DIPSWITCH")) {
            let mut p = x.split('/');
            if let (Some(tag), Some(mask)) = (p.next(), p.next())
                && let Some(i) = tags.iter().position(|t| *t == tag)
            {
                switches[i] |= hex(mask);
            }
        }
        let (mut free, mut difficulty, mut four) = (Vec::new(), None, false);
        for x in columns.next().unwrap_or("").split(' ').filter(|x| !x.is_empty()) {
            let p: Vec<&str> = x.split('/').collect();
            if let [kind, port, mask, values] = p[..] {
                let port = port.parse::<usize>().unwrap_or(0);
                let values: Vec<u8> = values.split(',').map(hex).collect();
                match kind {
                    "W" => four = true,
                    "F" => free.push((port, hex(mask), values[0])),
                    _ => difficulty = Some((port, hex(mask), values)),
                }
            }
        }
        let factory = ports.idle.clone();
        Ok(Self {
            ports,
            factory,
            switches,
            free,
            difficulty,
            stick: true,
            four,
            ways: [[0; 2]; 4],
        })
    }

    /// Sets the switches as `config` asks.
    pub fn configure(&mut self, config: &DriverConfig) {
        let idle = &mut self.ports.idle;
        idle.clone_from(&self.factory);
        if let Some((port, mask, values)) = &self.difficulty {
            let last = values.len() - 1;
            let at = match config.difficulty {
                Difficulty::Default => None,
                Difficulty::Easiest => Some(0),
                Difficulty::Easy => Some((last + 2) / 4),
                Difficulty::Normal => Some(last / 2),
                Difficulty::Hard => Some((last * 3 + 1) / 4),
                Difficulty::Hardest => Some(last),
            };
            if let Some(at) = at {
                idle[*port] = idle[*port] & !mask | values[at.min(last)];
            }
        }
        if config.free_play {
            for &(port, mask, value) in &self.free {
                idle[port] = idle[port] & !mask | value;
            }
        }
        let banks = (0..idle.len()).filter(|&i| self.switches[i] != 0);
        for (port, own) in banks.zip([config.dip_a, config.dip_b]) {
            if own != 0 {
                idle[port] = idle[port] & !self.switches[port] | own & self.switches[port];
            }
        }
    }

    /// Each port's value with `input` held, the left sticks standing for the D-pads.
    pub fn read(&mut self, input: &FrameInput) -> Vec<u8> {
        if !self.stick {
            return self.ports.read(input);
        }
        let mut input = *input;
        for (pad, axes) in input.pads.iter_mut().zip(&input.axes) {
            let (x, y) = eight_ways(axes[0], axes[1]);
            if (x, y) != (0, 0) {
                let ways = [(x < 0, ArcadePad::LEFT), (x > 0, ArcadePad::RIGHT)];
                let more = [(y > 0, ArcadePad::UP), (y < 0, ArcadePad::DOWN)];
                pad.0 &= !(ArcadePad::LEFT | ArcadePad::RIGHT | ArcadePad::UP | ArcadePad::DOWN);
                for (on, way) in ways.into_iter().chain(more) {
                    pad.0 |= if on { way } else { 0 };
                }
            }
        }
        if self.four {
            for (pad, [held, seen]) in input.pads.iter_mut().zip(&mut self.ways) {
                let now = pad.0 & WAYS;
                let diagonal = |w: u16| w & ACROSS != 0 && w & !ACROSS != 0;
                if now != *held {
                    // Between two ways, the newer one counts, and then the one across.
                    let newer = now & !*held;
                    *seen = match (diagonal(now), diagonal(newer)) {
                        (false, _) => now,
                        (_, false) => newer,
                        _ => now & ACROSS,
                    };
                    *held = now;
                }
                pad.0 = pad.0 & !WAYS | *seen;
            }
        }
        self.ports.read(&input)
    }

    /// What a savestate holds.
    pub fn state(&mut self, io: &mut StateIo) {
        self.ways.state(io);
    }
}

fn hex(x: &str) -> u8 {
    u8::from_str_radix(x, 16).unwrap_or(0)
}

/// A stick as -1, 0 or 1 across and up, in eight equal ways.
#[must_use]
pub fn eight_ways(x: i16, y: i16) -> (i32, i32) {
    const TAN_22: f32 = 0.414;
    let (x, y) = (f32::from(x), f32::from(y));
    if x * x + y * y < 11_000.0 * 11_000.0 {
        return (0, 0);
    }
    let way = |v: f32, other: f32| {
        if v.abs() > TAN_22 * other.abs() { if v > 0.0 { 1 } else { -1 } } else { 0 }
    };
    (way(x, y), way(y, x))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_board::ROM_SETS;

    #[test]
    fn settings_move_the_switches_and_nothing_else() {
        let name = ROM_SETS[0].shortname;
        let table = format!(
            "{name}\t01\t70\tIN0/1/1/COIN1 DSW/f0/70/DIPSWITCH\tF/1/80/0 D/1/30/0,10,20,30\n"
        );
        let mut i = Inputs::new(&table, &["IN0", "DSW"], ROM_SETS[0]).unwrap();
        let mut c = DriverConfig::default();
        i.configure(&c);
        assert_eq!(i.read(&FrameInput::default()), [0x01, 0x70]);
        c.difficulty = Difficulty::Easiest;
        i.configure(&c);
        assert_eq!(i.read(&FrameInput::default()), [0x01, 0x40]);
        (c.difficulty, c.dip_a) = (Difficulty::Default, 0x2F);
        i.configure(&c);
        assert_eq!(i.read(&FrameInput::default()), [0x01, 0x20]);
    }
}
