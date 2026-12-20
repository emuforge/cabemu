//! cabemu standalone application and core descriptor (`EMULATOR` / `CORE`).
//!
//! Joins `cabemu-core` to `forge-app` with a flat settings list, 4-player
//! 6-button arcade controls, analog stick and pointer forwarding, split-set
//! sibling archive and disk (CHD) resolution via `CompanionFiles`, and desktop metadata.
#![deny(unsafe_code)]

use std::sync::{Arc, OnceLock};

use cabemu_core::{
    ArcadePad, CPU_SPEED_CHOICES, Console as ArcadeConsole, CoreSettings, CpuMode, Difficulty,
    DiskSource, RawInput, Region, RomIndex, RomSource, RotationMode, ServiceInputMode, TurboRate,
    ZipEntry, cpu_speed_from_index, read_zip_directory_from, read_zip_entry_from,
};
use forge_app::screen::Screen;
use forge_app::standalone::{
    Axis, Button, CompanionFiles, Console, Core, Emulator, Input, Opens, PLAYERS, Pointer, Setting,
    Start, Values,
};

const fn btn(name: &'static str, pad: &'static str) -> Button {
    Button { name, pad }
}

/// Standard 6-button arcade fightstick + cabinet utility switches + optional combo macros.
///
/// Order matches `cabemu_core::ArcadePad` bits `0..=12` and macro triggers `13..=16`, then [`OTHERS`],
/// and every lower-case name matches `assets/controller/cabemu-layout.toml`.
static BUTTONS: [Button; 23] = [
    btn("up", "up"),
    btn("down", "down"),
    btn("left", "left"),
    btn("right", "right"),
    btn("button1", "south"),
    btn("button2", "east"),
    btn("button3", "west"),
    btn("button4", "north"),
    btn("button5", "l1"),
    btn("button6", "r1"),
    btn("start", "start"),
    btn("coin", "select"),
    btn("service", "r3"),
    btn("macro_3p", "l2"),
    btn("macro_3k", "r2"),
    btn("macro_ab", "l3"),
    btn("macro_cd", "none"),
    // The other players' coins and starts, for the keyboard, which is the first player's.
    btn("start2", "none"),
    btn("start3", "none"),
    btn("start4", "none"),
    btn("coin2", "none"),
    btn("coin3", "none"),
    btn("coin4", "none"),
];

/// Where `start2` is in [`BUTTONS`], and `coin2`.
const OTHERS: [u32; 2] = [17, 20];

/// What each player holds, with the other players' coins and starts that the first one holds.
fn held(input: &[Input; PLAYERS]) -> [u32; 4] {
    let own = (1 << OTHERS[0]) - 1;
    let first = input[0].buttons;
    let mut all = [0; 4];
    for (player, held) in all.iter_mut().enumerate() {
        *held = input[player].buttons & own;
        if player > 0 {
            let pressed = |from: u32| first >> (from + player as u32 - 1) & 1;
            *held |= pressed(OTHERS[0]) * u32::from(ArcadePad::START);
            *held |= pressed(OTHERS[1]) * u32::from(ArcadePad::COIN);
        }
    }
    all
}

/// Analog axes exposed for boards that use dual analog sticks, steering wheels, yokes, or pedals.
static AXES: [Axis; 4] = [
    Axis { names: ["stick_left", "stick_right"], pad: "left_x", keys: 32767 },
    Axis { names: ["stick_down", "stick_up"], pad: "left_y", keys: 32767 },
    Axis { names: ["right_left", "right_right"], pad: "right_x", keys: 32767 },
    Axis { names: ["right_down", "right_up"], pad: "right_y", keys: 32767 },
];

/// Analog pressure button indices into [`BUTTONS`] (`13` = L2, `14` = R2) for smooth racing pedals
/// and throttle/trigger input when fighting-game `button_macros` is disabled.
static ANALOG_TRIGGERS: [usize; 2] = [13, 14];

// Flat settings indices ordered by player frequency.
const SETTING_ROTATION: usize = 0;
const SETTING_SERVICE_INPUT: usize = 1;
const SETTING_REGION: usize = 2;
const SETTING_FREE_PLAY: usize = 3;
const SETTING_DIFFICULTY: usize = 4;
const SETTING_DIP_A: usize = 5;
const SETTING_DIP_B: usize = 6;
const SETTING_SAVE_NVRAM: usize = 7;
const SETTING_ANALOG_SENS: usize = 8;
const SETTING_CPU_SPEED: usize = 9;
const SETTING_BUTTON_MACROS: usize = 10;
const SETTING_AUTOFIRE_RATE: usize = 11;
const SETTING_ARCADE_LOWPASS: usize = 12;
const SETTING_SAVE_HISCORES: usize = 13;
const SETTING_FAST_BOOT: usize = 14;
const SETTING_CROSSHAIR: usize = 15;
const SETTING_GUN_DEAD_ZONE: usize = 16;
const SETTING_GUN_EDGE: usize = 17;
const SETTING_STEER_DEAD_ZONE: usize = 18;
const SETTING_STEER_RANGE: usize = 19;
const SETTING_PEDAL_DEAD_ZONE: usize = 20;
const SETTING_RIGHT_STICK_SHOOTS: usize = 21;

const fn setting(
    name: &'static str,
    label: &'static str,
    values: Values,
    default: i32,
    at_reset: bool,
    per_game: bool,
) -> Setting {
    Setting { name, label, values, default, at_reset, on_controls: false, excludes: "", per_game }
}

static SETTINGS: [Setting; 22] = [
    setting("rotation", "Screen rotation", Values::Choice(&RotationMode::CHOICES), 0, false, true),
    setting(
        "service_input",
        "Service / Test input",
        Values::Choice(&ServiceInputMode::CHOICES),
        0,
        false,
        false,
    ),
    setting("region", "Region", Values::Choice(&Region::CHOICES), 0, true, false),
    setting("free_play", "Free Play", Values::Toggle, 0, false, false),
    setting("difficulty", "Difficulty", Values::Choice(&Difficulty::CHOICES), 0, true, false),
    setting("dip_a", "DIP Switch Bank A", Values::Range(0, 255, 1, ""), 0, true, true),
    setting("dip_b", "DIP Switch Bank B", Values::Range(0, 255, 1, ""), 0, true, true),
    setting("nvram_save", "Save NVRAM / EEPROM", Values::Toggle, 1, true, false),
    setting(
        "analog_sensitivity",
        "Analog / pointer sensitivity",
        Values::Range(25, 300, 25, "%"),
        100,
        false,
        false,
    ),
    setting("cpu_speed", "CPU Speed", Values::Choice(&CPU_SPEED_CHOICES), 0, false, true),
    setting("button_macros", "Button macros", Values::Toggle, 0, false, false),
    setting("autofire_rate", "Autofire rate", Values::Choice(&TurboRate::CHOICES), 0, false, false),
    setting("arcade_lowpass", "Arcade low-pass filter", Values::Toggle, 0, false, false),
    setting("hiscores", "Save high scores", Values::Toggle, 0, true, false),
    setting("fast_boot", "Fast boot", Values::Toggle, 0, true, false),
    setting("crosshair", "Light-gun crosshair", Values::Toggle, 1, false, false),
    setting(
        "gun_dead_zone",
        "Light-gun stick dead zone",
        Values::Range(0, 20, 1, "%"),
        6,
        false,
        false,
    ),
    setting("gun_edge", "Light-gun stick edge", Values::Range(0, 15, 1, "%"), 4, false, false),
    setting("steer_dead_zone", "Steering dead zone", Values::Range(0, 20, 1, "%"), 3, false, false),
    setting("steer_range", "Steering range", Values::Range(50, 100, 5, "%"), 100, false, false),
    setting("pedal_dead_zone", "Pedal dead zone", Values::Range(0, 20, 1, "%"), 4, false, false),
    setting("right_stick_shoots", "Right stick shoots", Values::Toggle, 1, false, true),
];

/// What `forge-app` runs.
pub static EMULATOR: Emulator = Emulator {
    name: "cabemu",
    version: env!("CARGO_PKG_VERSION"),
    commit: option_env!("EMUFORGE_BUILD_COMMIT"),
    files: &["zip"],
    buttons: &BUTTONS,
    own_screen: false,
    settings: &SETTINGS,
    help: "\
Gamepad: D-pad or left/right sticks, Buttons 1-4 (face), Buttons 5-6 (L1/R1)
Driving: Left Stick or D-pad (steer), R2 / A (gas), L2 / B (brake), R1 / L1 (gear up / down), X then Y (the cabinet's other buttons)
The menu's How to play page shows each game's controls
Light guns: mouse, either stick or D-pad aim; R2 / A / left click fire, L2 / B / right click second button, X shoots off screen
Cabinet: Start, Select (Coin), R3 (Service)
Arcade macros (when enabled): L2 (3P), R2 (3K), L3 (A+B)",
    load: |game, start| Ok(Box::new(Game::load(game, start)?)),
};

fn settings_from_start(start: &Start) -> CoreSettings {
    let at = |idx: usize, fallback: i32| start.settings().get(idx).copied().unwrap_or(fallback);
    CoreSettings {
        rotation: RotationMode::from_index(at(SETTING_ROTATION, 0).max(0) as usize),
        service_input: ServiceInputMode::from_index(at(SETTING_SERVICE_INPUT, 0).max(0) as usize),
        region: Region::from_index(at(SETTING_REGION, 0).max(0) as usize),
        free_play: at(SETTING_FREE_PLAY, 0) != 0,
        difficulty: Difficulty::from_index(at(SETTING_DIFFICULTY, 0).max(0) as usize),
        dip_a: at(SETTING_DIP_A, 0).clamp(0, 255) as u8,
        dip_b: at(SETTING_DIP_B, 0).clamp(0, 255) as u8,
        save_nvram: at(SETTING_SAVE_NVRAM, 1) != 0,
        analog_sensitivity_pct: at(SETTING_ANALOG_SENS, 100).clamp(25, 300) as u16,
        cpu_speed: cpu_speed_from_index(at(SETTING_CPU_SPEED, 0).max(0) as usize),
        button_macros: at(SETTING_BUTTON_MACROS, 0) != 0,
        autofire_rate: TurboRate::from_index(at(SETTING_AUTOFIRE_RATE, 0).max(0) as usize),
        arcade_lowpass: at(SETTING_ARCADE_LOWPASS, 0) != 0,
        save_hiscores: at(SETTING_SAVE_HISCORES, 0) != 0,
        fast_boot: at(SETTING_FAST_BOOT, 0) != 0,
        crosshair: at(SETTING_CROSSHAIR, 1) != 0,
        gun_dead_zone_pct: at(SETTING_GUN_DEAD_ZONE, 6).clamp(0, 20) as u8,
        gun_edge_pct: at(SETTING_GUN_EDGE, 4).clamp(0, 15) as u8,
        steer_dead_zone_pct: at(SETTING_STEER_DEAD_ZONE, 3).clamp(0, 20) as u8,
        steer_range_pct: at(SETTING_STEER_RANGE, 100).clamp(50, 100) as u8,
        pedal_dead_zone_pct: at(SETTING_PEDAL_DEAD_ZONE, 4).clamp(0, 20) as u8,
        right_stick_shoots: at(SETTING_RIGHT_STICK_SHOOTS, 1) != 0,
        cpu: CpuMode::Fast,
    }
}

/// The files next to the game: the game's folder on a native host and the files mounted in memory
/// (a web page's, a `.zip`'s siblings). Archives are read a directory or an entry at a time, every
/// archive is in the index that finds a ROM by checksum, and disks are opened in place.
struct Companions<'a> {
    files: &'a CompanionFiles,
    index: OnceLock<Arc<RomIndex>>,
}

impl RomSource for Companions<'_> {
    fn read_archive(&self, filename: &str) -> Option<Vec<u8>> {
        self.files.read(filename).map(|bytes| bytes.to_vec())
    }

    fn open_disk(&self, path: &str) -> Option<Box<dyn DiskSource>> {
        self.files.open(path)
    }

    fn archive_entries(&self, filename: &str) -> Option<Vec<ZipEntry>> {
        read_zip_directory_from(&mut self.files.open(filename)?).ok()
    }

    fn read_entry(
        &self,
        filename: &str,
        entry: &ZipEntry,
        max: u64,
    ) -> Option<Result<Vec<u8>, String>> {
        Some(read_zip_entry_from(&mut self.files.open(filename)?, entry, max))
    }

    fn rom_index(&self) -> Option<Arc<RomIndex>> {
        let index = self.index.get_or_init(|| {
            let memory = RomIndex::from_memory(
                self.files.in_memory().iter().map(|(name, bytes)| (name.as_str(), &bytes[..])),
            );
            #[cfg(not(target_family = "wasm"))]
            if let Some(dir) = self.files.dir() {
                let folder = cabemu_core::folder_index(dir);
                return if memory.archives() == 0 {
                    folder
                } else {
                    Arc::new(folder.joined(&memory))
                };
            }
            Arc::new(memory)
        });
        Some(Arc::clone(index))
    }
}

struct Game {
    console: ArcadeConsole,
    id_data: Vec<u8>,
    last_dims: (u32, u32),
}

impl Game {
    fn load(bytes: &[u8], start: &Start) -> Result<Self, String> {
        let settings = settings_from_start(start);
        let source = Companions { files: start.companions(), index: OnceLock::new() };
        let mut console = ArcadeConsole::load(bytes, start.game_name(), &source, settings)?;
        let id_data = format!("cabemu:set:{}", console.rom_set().canonical_parent()).into_bytes();

        if (settings.save_nvram || settings.save_hiscores)
            && let Some(saved) = start.battery(&id_data)?
        {
            let _ = console.load_battery(&saved);
        }

        let dims = (console.rom_set().screen.width, console.rom_set().screen.height);
        Ok(Self { console, id_data, last_dims: dims })
    }
}

impl Game {
    /// Sticks and analog triggers for analog boards and for light guns, which the sticks aim.
    fn analog_controls(&self) -> bool {
        self.console.uses_sticks()
    }
}

impl Console for Game {
    fn data(&self) -> Vec<u8> {
        self.id_data.clone()
    }

    fn game_id(&self) -> Option<String> {
        Some(self.console.canonical_id().to_owned())
    }

    fn title(&self) -> Option<String> {
        Some(self.console.rom_set().description.to_owned())
    }

    fn about(&self) -> (&'static str, String) {
        let mut board = self.console.hardware_summary();
        // ROMs that differ from the dumps the set lists may change the game: the player is told.
        let other_dumps = self.console.load_warnings().len();
        if let Some(modified) = self.console.modified() {
            board.push_str(&format!(", {modified}"));
        } else if other_dumps > 0 {
            let s = if other_dumps == 1 { "" } else { "s" };
            board.push_str(&format!(", {other_dumps} ROM{s} from another dump"));
        }
        ("Board", board)
    }

    fn shows_setting(&self, setting: usize) -> bool {
        // The light-gun settings apply only to a board with guns, the driving ones only to a
        // board with driving controls.
        match setting {
            SETTING_CROSSHAIR | SETTING_GUN_DEAD_ZONE | SETTING_GUN_EDGE => {
                self.console.light_guns() > 0
            }
            SETTING_STEER_DEAD_ZONE | SETTING_STEER_RANGE | SETTING_PEDAL_DEAD_ZONE => {
                self.console.has_driving_controls()
            }
            _ => true,
        }
    }

    fn hints(&self) -> Vec<(String, String)> {
        let hints = self.console.control_hints().into_iter();
        hints.map(|(control, does)| (control.to_owned(), does.to_owned())).collect()
    }

    fn controller(&self) -> Option<String> {
        Some(self.console.controller())
    }

    fn uses_mouse(&self) -> bool {
        self.console.rom_set().uses_pointer
    }

    fn set_pointer(&mut self, pointer: Pointer) {
        let (w, h) = self.last_dims;
        let (x, y, on_screen) = match pointer.dot {
            Some((px, py)) if w > 0 && h > 0 => (
                (px as f32 / w as f32).clamp(0.0, 1.0),
                (py as f32 / h as f32).clamp(0.0, 1.0),
                true,
            ),
            _ => (0.0, 0.0, false),
        };
        self.console.set_pointer(x, y, pointer.buttons[0], pointer.buttons[1], on_screen);
    }

    fn axes(&self) -> &'static [Axis] {
        if self.analog_controls() { &AXES } else { &[] }
    }

    fn analog(&self) -> &'static [usize] {
        if self.analog_controls() { &ANALOG_TRIGGERS } else { &[] }
    }

    fn step(&mut self, input: &[Input; PLAYERS]) -> Result<(), String> {
        self.console.set_triggers([
            [input[0].pressure[0], input[0].pressure[1]],
            [input[1].pressure[0], input[1].pressure[1]],
            [input[2].pressure[0], input[2].pressure[1]],
            [input[3].pressure[0], input[3].pressure[1]],
        ]);
        let raw = RawInput {
            buttons: held(input),
            axes: [input[0].axes, input[1].axes, input[2].axes, input[3].axes],
        };
        self.console.step_frame(&raw);
        Ok(())
    }

    fn reset(&mut self) -> bool {
        self.console.reset();
        true
    }

    fn present(&mut self, screen: &mut Screen<'_>) -> Result<(), String> {
        let (w, h, rgba) = self.console.video_output();
        self.last_dims = (w, h);
        let dst = screen.pixels(w, h);
        if dst.len() != rgba.len() {
            return Err(format!("video frame size mismatch for {w}x{h}"));
        }
        dst.copy_from_slice(rgba);
        Ok(())
    }

    fn square(&self) -> f64 {
        self.console.display_aspect()
    }

    fn preferred_shape(&self) -> Option<f64> {
        Some(self.console.display_aspect())
    }

    fn sound(&self) -> &[i16] {
        self.console.audio_samples()
    }

    fn sound_rate(&self) -> f64 {
        f64::from(self.console.audio_sample_rate())
    }

    fn frame_rate(&self) -> f64 {
        self.console.frame_rate()
    }

    fn set(&mut self, setting: usize, value: i32) {
        let mut s = *self.console.settings();
        match setting {
            SETTING_ROTATION => s.rotation = RotationMode::from_index(value.max(0) as usize),
            SETTING_SERVICE_INPUT => {
                s.service_input = ServiceInputMode::from_index(value.max(0) as usize)
            }
            SETTING_FREE_PLAY => s.free_play = value != 0,
            SETTING_ANALOG_SENS => s.analog_sensitivity_pct = value.clamp(25, 300) as u16,
            SETTING_CPU_SPEED => s.cpu_speed = cpu_speed_from_index(value.max(0) as usize),
            SETTING_BUTTON_MACROS => s.button_macros = value != 0,
            SETTING_AUTOFIRE_RATE => s.autofire_rate = TurboRate::from_index(value.max(0) as usize),
            SETTING_ARCADE_LOWPASS => s.arcade_lowpass = value != 0,
            SETTING_CROSSHAIR => s.crosshair = value != 0,
            SETTING_GUN_DEAD_ZONE => s.gun_dead_zone_pct = value.clamp(0, 20) as u8,
            SETTING_GUN_EDGE => s.gun_edge_pct = value.clamp(0, 15) as u8,
            SETTING_STEER_DEAD_ZONE => s.steer_dead_zone_pct = value.clamp(0, 20) as u8,
            SETTING_STEER_RANGE => s.steer_range_pct = value.clamp(50, 100) as u8,
            SETTING_PEDAL_DEAD_ZONE => s.pedal_dead_zone_pct = value.clamp(0, 20) as u8,
            SETTING_RIGHT_STICK_SHOOTS => s.right_stick_shoots = value != 0,
            _ => return,
        }
        self.console.set_settings(s);
    }

    fn save_state(&mut self) -> Vec<u8> {
        self.console.save_state()
    }

    fn load_state(&mut self, state: &[u8]) -> Result<(), String> {
        self.console.load_state(state)
    }

    fn battery(&self) -> Option<&[u8]> {
        self.console.battery()
    }

    fn load_battery(&mut self, kept: &[u8]) -> bool {
        self.console.load_battery(kept)
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        self.console.system_ram()
    }
}

/// Core descriptor consumed by `cabemu-libretro`, `forge-c`, and `cabemu-wasm`.
pub static CORE: Core = Core { emulator: &EMULATOR, opens: Opens::Files };

/// Desktop metadata (icon and `.desktop` entry).
pub const DESKTOP: forge_app::desktop::App = forge_app::desktop::App {
    id: "cabemu",
    icon: Some(include_bytes!("../../../packaging/linux/cabemu.png")),
    entry: Some(include_str!("../../../packaging/linux/cabemu.desktop")),
};

/// Desktop standalone entry point.
#[cfg(not(target_os = "android"))]
pub fn main() -> std::process::ExitCode {
    forge_app::desktop::set(DESKTOP);
    forge_app::standalone::main(&EMULATOR)
}

/// Android entry point.
#[cfg(all(target_os = "android", feature = "activity"))]
#[allow(unsafe_code, reason = "the activity finds the app by this name")]
#[unsafe(no_mangle)]
fn android_main(app: forge_app::standalone::AndroidApp) {
    forge_app::standalone::android_main(&EMULATOR, app);
}

#[cfg(test)]
mod tests {
    use super::*;
    use cabemu_core::build_stored_zip;

    fn default_settings() -> Vec<i32> {
        SETTINGS.iter().map(|s| s.default).collect()
    }

    fn test_zip() -> Vec<u8> {
        build_stored_zip(&[("test.rom", b"CABEMU_TEST_ROM_V1\0\0\0\0\0\0\0\0\0\0\0\0\0\0")])
    }

    /// A parent and a clone that shares its graphics, with a program of its own.
    fn parent_and_clone() -> [&'static cab_rom::RomSetDesc; 2] {
        let rom = |name: &'static str, data: &[u8], offset| cab_rom::RomEntry {
            name,
            size: data.len(),
            crc32: cab_rom::crc32(data),
            offset,
            flags: cab_rom::RomFlags::NONE,
        };
        let set = |shortname, parent, program| {
            let entries: &'static [cab_rom::RomEntry] =
                Box::leak(Box::new([program, rom("gfx.2", b"GFX2", 4)]));
            let regions: &'static [cab_rom::RomRegionDesc] =
                Box::leak(Box::new([cab_rom::RomRegionDesc {
                    name: "maincpu",
                    total_size: 8,
                    fill_byte: 0,
                    entries,
                }]));
            let base =
                **cabemu_core::catalog().sets.iter().find(|d| d.shortname == "cabtest").unwrap();
            &*Box::leak(Box::new(cab_rom::RomSetDesc { shortname, parent, regions, ..base }))
        };
        [
            set("game", None, rom("prog.1", b"PAR1", 0)),
            set("gamej", Some("game"), rom("progj.1", b"JAP1", 0)),
        ]
    }

    #[test]
    fn zips_that_a_web_page_mounts_give_a_split_clone_its_parents_roms() {
        let sets = parent_and_clone();
        let catalog = cab_rom::Catalog::of_sets(&sets);
        let split = build_stored_zip(&[("progj.1", b"JAP1")]);
        let parent = build_stored_zip(&[("prog.1", b"PAR1"), ("gfx.2", b"GFX2")]);
        let merged = build_stored_zip(&[
            ("prog.1", b"PAR1"),
            ("gfx.2", b"GFX2"),
            ("gamej/progj.1", b"JAP1"),
        ]);
        // The parent's archive under its own name, merged, or under another name.
        for (name, bytes) in [("game.zip", &parent), ("game.zip", &merged), ("other.zip", &parent)]
        {
            let files =
                CompanionFiles::from_memory(vec![(name.to_owned(), Arc::from(bytes.clone()))]);
            let source = Companions { files: &files, index: OnceLock::new() };
            let (set, id) =
                cab_rom::load_best(&split, Some("gamej.zip"), &catalog, &source).unwrap();
            assert_eq!(id.shortname, "gamej");
            assert_eq!(set.region("maincpu").unwrap(), b"JAP1GFX2", "with {name}");
            let index = source.rom_index().unwrap();
            assert!(index.find(cab_rom::crc32(b"GFX2"), 4, None).is_some(), "every mounted file");
        }
    }

    #[test]
    fn the_keyboard_has_the_other_players_coins_and_starts() {
        let bit = |name: &str| 1 << BUTTONS.iter().position(|b| b.name == name).expect(name);
        let hold = |names: &[&str]| {
            let mut input = [Input::default(); PLAYERS];
            input[0].buttons = names.iter().map(|name| bit(name)).sum();
            held(&input)
        };
        let (start, coin) = (bit("start"), bit("coin"));
        assert_eq!(hold(&["start", "coin2", "up"]), [start | 1, coin, 0, 0]);
        assert_eq!(hold(&["start2", "start4", "coin3"]), [0, start, coin, start]);
        assert_eq!((start, coin), (u32::from(ArcadePad::START), u32::from(ArcadePad::COIN)));
    }

    #[test]
    fn controller_layout_matches_all_emulator_buttons_and_axes() {
        let layout = include_str!("../../../assets/controller/cabemu-layout.toml");
        for b in BUTTONS {
            let needle = format!("id = \"{}\"", b.name);
            assert!(layout.contains(&needle), "controller layout missing button '{}'", b.name);
        }
        for axis in AXES {
            for dir in axis.names {
                assert!(layout.contains(dir), "controller layout missing axis direction '{dir}'");
            }
        }
    }

    #[test]
    fn standalone_console_loads_steps_rotates_and_saves_state() {
        let defaults = default_settings();
        let start = Start::for_tests(&defaults).with_game_name("cabtest_v.zip");
        let mut game = Game::load(&test_zip(), &start).unwrap();

        let input = [Input::default(); PLAYERS];
        game.step(&input).unwrap();

        let (mut fb, mut scratch) = (Vec::new(), Vec::new());
        game.present(&mut Screen::in_memory(&mut fb, &mut scratch)).unwrap();
        assert_eq!(fb.len(), 224 * 288 * 4);

        // Live switch to TATE mode keeps native 288x224 orientation.
        game.set(SETTING_ROTATION, RotationMode::Tate.to_index() as i32);
        let mut tate_fb = Vec::new();
        game.present(&mut Screen::in_memory(&mut tate_fb, &mut scratch)).unwrap();
        assert_eq!(tate_fb.len(), 288 * 224 * 4);

        let state = game.save_state();
        game.load_state(&state).unwrap();

        // Analog test board exposes all 4 axes and L2/R2 analog triggers; non-analog board exposes none.
        assert!(game.axes().is_empty());
        assert!(game.analog().is_empty());
        let analog_start = Start::for_tests(&defaults).with_game_name("cabtest.zip");
        let analog_game = Game::load(&test_zip(), &analog_start).unwrap();
        assert_eq!(analog_game.axes().len(), 4);
        assert_eq!(analog_game.analog(), &[13, 14]);
        assert_eq!(analog_game.controller().as_deref(), Some("6-analog"));
    }

    #[test]
    fn a_board_without_guns_or_driving_controls_hides_their_settings() {
        let defaults = default_settings();
        let start = Start::for_tests(&defaults).with_game_name("cabtest.zip");
        let game = Game::load(&test_zip(), &start).unwrap();
        let hidden = [
            SETTING_CROSSHAIR,
            SETTING_GUN_DEAD_ZONE,
            SETTING_GUN_EDGE,
            SETTING_STEER_DEAD_ZONE,
            SETTING_STEER_RANGE,
            SETTING_PEDAL_DEAD_ZONE,
        ];
        for setting in hidden {
            assert!(!game.shows_setting(setting), "{setting}");
        }
        assert!(game.shows_setting(SETTING_ROTATION) && game.shows_setting(SETTING_FAST_BOOT));
    }
}
