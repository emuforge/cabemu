//! The cabemu compatibility lab: `forge-sweep` runner for 2D arcade ROM sets.
#![forbid(unsafe_code)]

use std::path::Path;
use std::process::ExitCode;

use cabemu_core::{Console as ArcadeConsole, CoreSettings, RawInput};
use forge_sweep::serde_json::json;
use forge_sweep::{Buttons, Lab, Machine, NotStarted, Notes, Picture};

static LAB: Lab = Lab {
    emulator: "cabemu",
    system: "arcade",
    commit: env!("LAB_COMMIT"),
    games: include_str!("../games.tsv"),
    kinds: &["zip"],
    identify,
    start,
};

fn identify(path: &Path) -> Result<String, String> {
    let (_desc, info) = cabemu_core::identify_file(path)?;
    Ok(info.id)
}

fn start(path: &Path) -> Result<Box<dyn Machine>, NotStarted> {
    let settings = CoreSettings { save_nvram: false, ..CoreSettings::default() };
    let console = ArcadeConsole::load_file(path, settings).map_err(NotStarted::Game)?;
    Ok(Box::new(LabMachine { console }))
}

struct LabMachine {
    console: ArcadeConsole,
}

fn buttons_to_bits(buttons: Buttons) -> u32 {
    let Buttons { start, yes, no, right, left, up, down } = buttons;
    let mut bits = 0u32;
    if up {
        bits |= 1 << 0;
    }
    if down {
        bits |= 1 << 1;
    }
    if left {
        bits |= 1 << 2;
    }
    if right {
        bits |= 1 << 3;
    }
    if yes {
        bits |= 1 << 4;
    }
    if no {
        bits |= 1 << 5;
    }
    if start {
        bits |= 1 << 10;
    }
    bits
}

impl Machine for LabMachine {
    fn rate(&self) -> f64 {
        self.console.frame_rate()
    }

    fn run_frame(&mut self, buttons: Buttons) -> Result<(), String> {
        let mut p1 = buttons_to_bits(buttons);
        // Insert a coin alongside Start so unattended sweeps enter gameplay past credit screens.
        if buttons.start {
            p1 |= 1 << 11;
        }
        let raw = RawInput { buttons: [p1, 0, 0, 0], axes: [[0; 4]; 4] };
        self.console.step_frame_opts(&raw, true, false);
        Ok(())
    }

    fn picture(&self) -> Picture {
        let (width, height, rgb) = self.console.picture_rgb();
        Picture { width: width as usize, height: height as usize, rgb }
    }

    fn save_state(&mut self) -> Vec<u8> {
        self.console.save_state()
    }

    fn load_state(&mut self, state: &[u8]) -> Result<(), String> {
        self.console.load_state(state)
    }

    fn notes(&self) -> Option<Notes> {
        let desc = self.console.rom_set();
        let what = json!({
            "shortname": desc.shortname,
            "parent": desc.canonical_parent(),
            "driver": desc.driver_id,
            "hardware": self.console.hardware_summary(),
        });
        Some(Notes { look: false, what })
    }
}

fn main() -> ExitCode {
    forge_sweep::main(&LAB)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn games_list_is_valid() {
        forge_sweep::games::check(LAB.games).unwrap();
    }

    #[test]
    fn each_lab_button_maps_to_a_distinct_bit() {
        let press = |f: fn(&mut Buttons)| {
            let mut b = Buttons::default();
            f(&mut b);
            buttons_to_bits(b)
        };
        let all = [
            press(|b| b.start = true),
            press(|b| b.yes = true),
            press(|b| b.no = true),
            press(|b| b.up = true),
            press(|b| b.down = true),
            press(|b| b.left = true),
            press(|b| b.right = true),
        ];
        let mut mask = 0u32;
        for bits in all {
            assert_eq!(bits.count_ones(), 1);
            assert_eq!(mask & bits, 0);
            mask |= bits;
        }
        assert_eq!(mask.count_ones(), 7);
    }
}
