//! The players' controls, coins and DIP switches, the same on every board but for their places.

use forge_state::{StateIo, Stateful};

use super::games::{Game, Io};
use crate::{ArcadePad, DriverConfig, FrameInput};

/// The ports as the program reads them, a 0 for what is pressed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ports {
    /// Player 1's stick and buttons in the low byte, and the others'.
    pub p1: u16,
    /// Player 2.
    pub p2: u16,
    /// Player 3.
    pub p3: u16,
    /// Player 4.
    pub p4: u16,
    /// Coins, starts and service.
    pub coins: u16,
    /// The DIP switches.
    pub dsw: [u16; 2],
}

/// The inputs of one board.
#[derive(Clone, Debug)]
pub struct Inputs {
    io: Io,
    defaults: [u16; 2],
    /// Frames each coin slot still reads as pressed, and whether its switch was down.
    coin: [u8; 2],
    was: [bool; 2],
    /// The ports.
    pub ports: Ports,
}

/// Frames that a coin holds its switch, however long the button is held.
const COIN_FRAMES: u8 = 2;

impl Inputs {
    /// The inputs of `game`.
    #[must_use]
    pub fn new(game: &Game, config: &DriverConfig) -> Self {
        Self::of(game.io, game.dsw, config)
    }

    /// The inputs of a board with its ports in the order `io` and its DIP switches at `dsw`.
    #[must_use]
    pub fn of(io: Io, dsw: [u16; 2], config: &DriverConfig) -> Self {
        let open = Ports { p1: 0xFF, p2: 0xFF, p3: 0xFF, p4: 0xFF, coins: 0xFFFF, dsw };
        let mut inputs = Self { io, defaults: dsw, coin: [0; 2], was: [false; 2], ports: open };
        inputs.configure(config);
        inputs
    }

    /// Sets the DIP switches: the board's own, or the banks that the settings give.
    pub fn configure(&mut self, config: &DriverConfig) {
        let mut dsw = self.defaults;
        let wide = matches!(self.io, Io::Karatour | Io::Lastfort | Io::Vmetal);
        if config.dip_a != 0 {
            dsw[0] = dsw[0] & 0xFF00 | u16::from(!config.dip_a);
        }
        if config.dip_b != 0 {
            let bank = u16::from(!config.dip_b);
            if wide {
                dsw[1] = dsw[1] & 0xFF00 | bank;
            } else {
                dsw[0] = dsw[0] & 0x00FF | bank << 8;
            }
        }
        self.ports.dsw = dsw;
    }

    /// Takes a frame's controls.
    pub fn latch(&mut self, input: &FrameInput) {
        use ArcadePad as P;
        for i in 0..2 {
            let down = input.pads[i].has(P::COIN);
            if down && !self.was[i] {
                self.coin[i] = COIN_FRAMES;
            } else {
                self.coin[i] = self.coin[i].saturating_sub(1);
            }
            self.was[i] = down;
        }
        let stick = |p: usize| {
            let pad = input.pads[p];
            // Up, down, left, right and buttons 1 to 4 are the pad's first eight bits.
            !(pad.0 & 0xFF) & 0xFF
        };
        let bit = |on: bool, n: u32| u16::from(on) << n;
        let coin = self.coin.map(|c| c != 0);
        let start = [0, 1, 2, 3].map(|p| input.pads[p].has(P::START));
        let credit = input.pads[0].has(P::SERVICE);
        let test = input.service_active || input.pads[0].has(P::TEST);
        let ports = &mut self.ports;
        (ports.p1, ports.p2, ports.p3, ports.p4) = (stick(0), stick(1), stick(2), stick(3));
        ports.coins = match self.io {
            Io::Vmetal => {
                ports.p1 = ports.p1 & !bit(true, 7) | bit(!start[0], 7);
                ports.p2 = ports.p2 & !bit(true, 7) | bit(!start[1], 7);
                !(bit(coin[0], 0) | bit(coin[1], 1) | bit(credit, 3) | bit(test, 4))
            }
            Io::Mouja => {
                ports.p1 = ports.p1 << 1 & 0xFF | 1;
                ports.p2 = ports.p2 << 1 & 0xFF | 1;
                0xFF & !(bit(start[0], 2)
                    | bit(start[1], 3)
                    | bit(coin[0], 4)
                    | bit(coin[1], 5)
                    | bit(credit, 6)
                    | bit(test, 7))
            }
            Io::Hyprduel => {
                ports.dsw[1] = self.defaults[1] & !(u16::from(test) << 15);
                !(bit(coin[0], 0)
                    | bit(coin[1], 1)
                    | bit(credit, 2)
                    | bit(start[0], 4)
                    | bit(start[1], 5))
            }
            Io::Blzntrnd => {
                0xFF & !(bit(credit, 0)
                    | bit(test, 1)
                    | bit(coin[0], 2)
                    | bit(coin[1], 3)
                    | bit(start[0], 4)
                    | bit(start[1], 5)
                    | bit(start[2], 6)
                    | bit(start[3], 7))
            }
            _ => {
                0x3F & !(bit(credit, 0)
                    | bit(coin[0], 2)
                    | bit(coin[1], 3)
                    | bit(start[0], 4)
                    | bit(start[1], 5))
            }
        };
    }
}

impl Stateful for Inputs {
    fn state(&mut self, io: &mut StateIo) {
        io.bytes(&mut self.coin);
        self.was[0].state(io);
        self.was[1].state(io);
        let p = &mut self.ports;
        for w in [&mut p.p1, &mut p.p2, &mut p.p3, &mut p.p4, &mut p.coins] {
            w.state(io);
        }
    }
}
