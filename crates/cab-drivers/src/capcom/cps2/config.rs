//! Capcom CPS-2 per-game board variants, input layouts, and special init flags.
//!
//! Derived from audited MAME `mame0289` (`src/mame/capcom/cps2.cpp`, BSD-3-Clause).

/// CPS-2 motherboard / daughterboard variant.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cps2Machine {
    /// Standard CPS-2 A+B board (16 MHz 68000, 8 MHz Z80, QSound).
    Standard,
    /// CPS-2 with Tournament Battle serial communication daughterboard (`ssf2tb*`).
    Comm,
    /// Dead-battery / Phoenix CPS-2 board (output registers mirrored at `0xFFFFF0..=0xFFFFFB`).
    Dead,
    /// Dead-battery / Phoenix CPS-2 board with communication daughterboard.
    DeadComm,
    /// `gigaman2` bootleg hardware (reordered GFX, unencrypted upper ROM, OKI6295 audio, no QSound).
    Gigaman2,
}

/// CPS-2 JAMMA + CN5 extra connector input layout.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cps2Input {
    /// 2 players, 6 buttons (standard Capcom 6-button fighting layout).
    Fight2P6B,
    /// 2 players, 6 buttons + ticket dispenser empty bit (`cps2_2p6bt`).
    Fight2P6BTicket,
    /// 4 players, 4 buttons (`ddtod`, `ddsom`, etc.).
    Play4P4B,
    /// 4 players, 2 buttons (`batcir` / `ringdest` 4P variants, etc.).
    Play4P2B,
    /// 3 players, 3 buttons (`avsp`, `armwar`, etc.).
    Play3P3B,
    /// 2 players, 3 buttons (`19xx`, `1944`, `progear`, `dimahoo`, `gigawing`, `mmatrix`, etc.).
    Play2P3B,
    /// 2 players, 2 buttons (`spf2t`, `mpang`, `megaman2`, `mmancp2u`, etc.).
    Play2P2B,
    /// 2 players, 1 button (`pgear` / puzzle variants).
    Play2P1B,
    /// 1 player, 2 buttons.
    Play1P2B,
    /// `cybots`: 2 players, 4 buttons (BTN4 mapped on IN1 like 6B kick harness).
    Cybots,
    /// `qndream`: 2 players, 4 quiz buttons on stick bits.
    Quiz2P4B,
    /// `ecofghtr`: 2 players, 3 buttons + optional rotary spinner mux.
    EcoFghtr,
    /// `pzloop2`: 2 players, 1 button + optional paddle mux.
    PzLoop2,
    /// `choko`: 1 player, 3 buttons, 2 coin chutes.
    Choko,
}

/// Per-game CPS-2 initialization quirk.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cps2Special {
    /// Standard encrypted CPS-2 board (`init_cps2`).
    Standard,
    /// Single-board CPS-2 without digital volume switches (`init_singbrd`).
    SingleBoard,
    /// `ecofghtr` spinner/joystick multiplexer (`init_ecofghtr`).
    EcoFghtr,
    /// `pzloop2` paddle/joystick multiplexer (`init_pzloop2`).
    PzLoop2,
    /// `gigaman2` GFX reorder + upper-2MiB opcode mirror + OKI6295 (`init_gigaman2`).
    Gigaman2,
}

/// Per-set runtime hardware configuration for a CPS-2 game.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cps2GameConfig {
    /// ROM set shortname matching `RomSetDesc::shortname`.
    pub shortname: &'static str,
    /// Board variant (`Standard`, `Comm`, `Dead`, `DeadComm`, `Gigaman2`).
    pub machine: Cps2Machine,
    /// JAMMA + CN5 input harness layout.
    pub input: Cps2Input,
    /// Game-specific initialization flag.
    pub special: Cps2Special,
    /// `true` for Mars Matrix sets (inverted coin lockout polarity).
    pub is_mmatrix: bool,
}

/// Default fallback configuration used for synthetic unit tests.
pub const DEFAULT_CPS2_CONFIG: Cps2GameConfig = Cps2GameConfig {
    shortname: "cps2_test",
    machine: Cps2Machine::Standard,
    input: Cps2Input::Fight2P6B,
    special: Cps2Special::Standard,
    is_mmatrix: false,
};
