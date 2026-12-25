//! Pure stepped 2D arcade emulator core (`cabemu-core`).
//!
//! Connects [`cab_rom`], [`cab_sched`], and [`cab_drivers`] behind a
//! front-end-agnostic stepped `Console` with zero windowing, audio device,
//! or platform dependencies. Every mode (standalone, libretro, `forge-c`,
//! WebAssembly, `-dev`, and `-lab`) runs this core.
#![forbid(unsafe_code)]

mod settings;
mod twin_aim;

pub use cab_drivers::CpuMode;
pub use cab_drivers::drive::DriveTuning;
pub use cab_drivers::gun::{AIM_ONE, GunAim, GunInput, StickTuning};
pub use cab_drivers::{
    ArcadeDriver, ArcadePad, COIN_START_HINTS, ControlHint, DYN_BUS, Difficulty, DriverConfig,
    FrameInput, PointerInput, Region, VideoFrame, standard_hints,
};
pub use cab_rom::{
    Catalog, DiskCheck, DiskDesc, DiskFlags, DiskSource, EmptyRomSource, FnRomSource, LoadedDisk,
    LoadedRomSet, MemoryRomSource, Orientation, Plan, RomIdentity, RomIndex, RomSetDesc, RomSource,
    ScreenSpec, SetDisks, Sha1, ZipEntry, build_stored_zip, canonical_parent_id, disk_paths, hex20,
    identify_bytes, read_zip_directory_from, read_zip_entry_from,
};
#[cfg(not(target_family = "wasm"))]
pub use cab_rom::{DirRomSource, identify_path};
#[cfg(not(target_family = "wasm"))]
pub use cab_rom::{folder_index, read_zip_directory};
pub use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, RotationAngle, RotationMode, Rotator};
pub use forge_extra_autofire::TurboRate;
pub use forge_extra_speed::PercentOverclock;
pub use settings::{CPU_SPEED_CHOICES, CoreSettings, ServiceInputMode, cpu_speed_from_index};

use cab_drivers::gun::draw_sight;
use forge_extra_autofire::{Autofire, apply_macros_consuming};
use forge_state::{StateIo, Stateful};

/// Magic header of the battery save: a count, then for each set its name and its [`SavePart`].
/// Front ends keep one save for a game's parent and clones, and a board may refuse the EEPROM
/// of another version, so each set reads its own part and keeps the others as they are.
const SAVE_MAGIC: &[u8; 5] = b"CABS\x02";

/// Magic header of version 1: one [`SavePart`], without the name of the set that wrote it.
const SAVE_MAGIC_V1: &[u8; 5] = b"CABS\x01";

/// The NVRAM and the high scores of one set, each after its length (`u32`, little-endian).
struct SavePart<'a> {
    nvram: &'a [u8],
    hiscore: &'a [u8],
}

/// Takes a block after its `u32` length off the front of `data`.
fn take_block<'a>(data: &mut &'a [u8]) -> Option<&'a [u8]> {
    let (len, rest) = data.split_first_chunk::<4>()?;
    let (block, rest) = rest.split_at_checked(u32::from_le_bytes(*len) as usize)?;
    *data = rest;
    Some(block)
}

fn put_block(out: &mut Vec<u8>, block: &[u8]) {
    out.extend_from_slice(&(block.len() as u32).to_le_bytes());
    out.extend_from_slice(block);
}

impl<'a> SavePart<'a> {
    fn read(mut data: &'a [u8]) -> Option<Self> {
        Some(Self { nvram: take_block(&mut data)?, hiscore: take_block(&mut data)? })
    }
}

/// The parts of a version 2 save after its magic: each set's name and its [`SavePart`]'s bytes.
fn read_parts(data: &[u8]) -> Option<Vec<(String, &[u8])>> {
    let (&count, mut rest) = data.split_first()?;
    (0..count)
        .map(|_| {
            let name = std::str::from_utf8(take_block(&mut rest)?).ok()?.to_owned();
            Some((name, take_block(&mut rest)?))
        })
        .collect()
}

/// Number of frames P1 Start must be held for [`ServiceInputMode::HoldStart`] (3 seconds at 60 Hz).
const HOLD_START_SERVICE_FRAMES: u16 = 180;

/// Bitmask of the 6 primary arcade action buttons (bits 4..=9 in raw front-end button order).
const ACTION_BUTTON_MASK: u32 = (1 << 4) | (1 << 5) | (1 << 6) | (1 << 7) | (1 << 8) | (1 << 9);

/// Default virtual arcade macro triggers in raw front-end button bit order:
/// - bit 13 (`macro_3p`): Buttons 1 + 2 + 3 (3 Punches)
/// - bit 14 (`macro_3k`): Buttons 4 + 5 + 6 (3 Kicks)
/// - bit 15 (`macro_ab`): Buttons 1 + 2 (A+B)
/// - bit 16 (`macro_cd`): Buttons 3 + 4 (C+D)
const MACRO_BINDINGS: [(u32, u32); 4] = [
    (1 << 13, (1 << 4) | (1 << 5) | (1 << 6)),
    (1 << 14, (1 << 7) | (1 << 8) | (1 << 9)),
    (1 << 15, (1 << 4) | (1 << 5)),
    (1 << 16, (1 << 6) | (1 << 7)),
];

/// Raw 4-player input delivered from a front end (before macros, autofire, and sensitivity).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RawInput {
    /// Raw button bitmasks per player (matching `Emulator::buttons` order).
    pub buttons: [u32; 4],
    /// Raw analog axes per player (`-32767..=32767`).
    pub axes: [[i16; 4]; 4],
}

/// Identifies a `.zip` ROM archive by its contents against every supported set and revision
/// ([`cab_rom::rank_sets`]), its name breaking ties.
///
/// # Errors
/// Returns an error if `zip_bytes` is not a valid ZIP or matches no supported game.
pub fn identify_zip(
    zip_bytes: &[u8],
    filename_hint: Option<&str>,
) -> Result<(&'static RomSetDesc, RomIdentity), String> {
    cab_rom::identify_in(zip_bytes, filename_hint, &catalog(), &EmptyRomSource)
}

/// Every supported set and revision ([`cab_drivers::registry::catalog`]).
#[must_use]
pub fn catalog() -> Catalog<'static> {
    cab_drivers::registry::catalog()
}

/// Ranks what `zip_bytes` may be loaded as, best first, with the archives `source` reaches.
///
/// # Errors
/// Returns an error if `zip_bytes` is not a valid ZIP or matches no supported game.
pub fn rank_sets(
    zip_bytes: &[u8],
    filename_hint: Option<&str>,
    source: &dyn RomSource,
) -> Result<Vec<Plan>, String> {
    cab_rom::rank_sets(zip_bytes, filename_hint, &catalog(), source)
}

/// Identifies a `.zip` ROM file on disk against all registered `cab-drivers` ROM sets.
///
/// # Errors
/// Returns an error if the file cannot be read or matches no supported game.
#[cfg(not(target_family = "wasm"))]
pub fn identify_file(path: &std::path::Path) -> Result<(&'static RomSetDesc, RomIdentity), String> {
    identify_path(path, &catalog())
}

/// The disk lists of every set that has disks.
#[must_use]
pub fn all_disk_sets() -> Vec<&'static SetDisks> {
    cab_drivers::registry::all_disk_sets()
}

/// The disks that `desc`'s set lists (CHDs), with its parent's for a clone that lists none.
#[must_use]
pub fn disks_of(desc: &RomSetDesc) -> &'static [DiskDesc] {
    cab_drivers::registry::disks_of(desc)
}

/// Looks for every disk of `desc` through `source`, and says what was found for each:
/// `<shortname>/<disk>.chd`, then `<parent>/<disk>.chd`, under the folder of the set's `.zip`.
#[must_use]
pub fn check_disks(desc: &RomSetDesc, source: &dyn RomSource) -> Vec<DiskCheck> {
    cab_rom::check_disks(desc, disks_of(desc), source)
}

/// Pure stepped 2D arcade emulator instance.
pub struct Console {
    driver: Box<dyn ArcadeDriver>,
    canonical_id: String,
    settings: CoreSettings,
    frame_count: u64,
    start_hold_frames: u16,
    autofire: [Autofire; 4],
    rotator: Rotator,
    lp_state: [i32; 2],
    filtered_audio: Vec<i16>,
    pointer: PointerInput,
    prev_pointer_xy: (f32, f32),
    has_prev_pointer: bool,
    triggers: [[u8; 2]; 4],
    save_buf: Vec<u8>,
    /// The parts of the save that other sets of this game wrote ([`SAVE_MAGIC`]); a version 1
    /// save that was not used is here without a name.
    other_saves: Vec<(String, Vec<u8>)>,
    /// Whether the set brings the NVRAM or EEPROM contents that its board starts with.
    factory_nvram: bool,
    /// How many light guns the set has (`0` for none).
    guns: usize,
    /// Each player's aim, in the picture the player sees.
    aims: [GunAim; 4],
    /// Which players have aimed or fired: only their sights are drawn.
    aimed: [bool; 4],
    /// Whether the mouse moved player 1's aim last (its own cursor shows it then).
    mouse_aims: bool,
    /// Whether the game draws the sights itself.
    own_sights: bool,
    /// Players whose gun aims with the right stick only.
    right_stick_only: [bool; 4],
    /// Whether the left stick presses the D-pad's directions here.
    left_is_pad: bool,
    /// The buttons that R2 and L2 press here.
    trigger_buttons: [u32; 2],
    /// The picture with the sights drawn on it.
    sight_buf: Vec<u8>,
    /// The set or revision that was loaded.
    identity: RomIdentity,
    /// The ROMs whose copy differs from the dump the set lists.
    load_warnings: Vec<String>,
    /// What it is a modified version of, when it is one.
    modified: Option<String>,
    /// The archives besides the set's own, its parent's and BIOS's that ROMs came from.
    borrowed: Vec<String>,
}

/// The games with two joysticks and no buttons, by their parent sets. Their boards read the second
/// one from the right stick and from the four face buttons.
const TWIN_STICKS: [&str; 16] = [
    "robotron", "smashtv", "totcarn", "kchamp", "kchampvs", "cclimber", "cloak", "roishtar",
    "bwidow", "krull", "liblrabl", "screwloo", "splat", "stargrds", "vanguard", "wacko",
];

/// The other games whose boards read the right stick for something of its own (an aim, a dial, a
/// second joystick), by their parent sets, with what forge's touch controls show beside it: the
/// buttons that the game has, and `fires` where pushing the stick all the way is the first one too.
/// The thumb that aims cannot press them, so the first is on R2 as well, and the second on L2.
const AIMS: [(&str, &str); 30] = [
    ("assault", "b1=fire"),
    ("bermudat", "fires;b1=fire;b2"),
    ("calibr50", "fires;b1=fire;b2"),
    ("chanbara", ""),
    ("dotron", "b1=fire;b2"),
    ("downtown", "fires;b1=fire;b2"),
    ("exterm", "b1=fire;b2"),
    ("firetrap", "b1=fire"),
    ("gondo", "fires;b1=fire;b2"),
    ("gundhara", "fires;b1=fire;b2;b3"),
    ("gwar", "fires;b1=fire;b2"),
    ("hbarrel", "fires;b1=fire;b2"),
    ("idsoccer", "b1;b2"),
    ("ikari", "fires;b1=fire;b2"),
    ("ikari3", "fires;b1=fire;b2;b3"),
    ("kroozr", "b1;b2"),
    ("metlhawk", "b1;b2"),
    ("midres", "fires;b1=fire;b2"),
    ("mplanets", "b1;b2"),
    ("outzone", "b1=fire;b2=bomb"),
    ("searchar", "fires;b1=fire;b2"),
    ("sheriff", "fires;b1=fire"),
    ("timesold", "fires;b1=fire;b2"),
    ("tnk3", "fires;b1=fire;b2"),
    ("tron", "b1=fire"),
    ("tutankhm", "b3=flash"),
    ("victroad", "fires;b1=fire;b2"),
    ("wizwarz", "r1=electrify"),
    ("worldwar", "fires;b1=fire;b2"),
    ("zwackery", "b1;b2;b3;b4"),
];

/// The sets of those games for a cabinet with a plain joystick, where the player faces the way he walks:
/// two of Ikari III's, *Midnight Resistance*'s that turns him with a third button, and bootlegs.
const PLAIN_JOYSTICKS: [&str; 10] = [
    "btlfieldb",
    "dogosokb",
    "downtownj",
    "gwarb",
    "ikari3",
    "ikari3k",
    "ikarijpb",
    "ikariram",
    "midres2",
    "tnk3b",
];

/// The game whose board shoots with the right stick by itself, with the joystick and fire button that the
/// cabinet has.
const SHOOTS_WITH_STICK: &str = "gundhara";

/// What touch controls show beside the right stick of this game, if its board reads one ([`AIMS`]).
fn aims_with(set: &RomSetDesc) -> Option<&'static str> {
    let parent = set.canonical_parent();
    let with = AIMS.iter().find(|(name, _)| *name == parent).map(|(_, with)| *with);
    with.filter(|_| !PLAIN_JOYSTICKS.contains(&set.shortname))
}

/// The buttons that R2 and L2 press in this game, and what each does: the first two of [`AIMS`].
fn triggers_of(set: &RomSetDesc) -> [Option<(u32, &'static str)>; 2] {
    let parts = aims_with(set).unwrap_or("").split(';');
    let mut buttons = parts.filter_map(|part| {
        let (id, does) = part.split_once('=').unwrap_or((part, ""));
        let (bit, name) = match id {
            "b1" => (4, "button 1"),
            "b2" => (5, "button 2"),
            "b3" => (6, "button 3"),
            "b4" => (7, "button 4"),
            "r1" => (9, "button 6"),
            _ => return None,
        };
        Some((1 << bit, if does.is_empty() { name } else { does }))
    });
    [buttons.next(), buttons.next()]
}

/// How far a trigger is pulled (of 255) when it is the button that [`triggers_of`] says.
const PULLED: u8 = 64;

/// What a driving board's hints say that the game has, in the words of forge's touch controls.
fn drive_parts(hints: &[ControlHint]) -> String {
    let brake = hints.iter().any(|(control, _)| *control == "L2 or B");
    let parts = hints.iter().filter_map(|&(control, does)| {
        Some(match control {
            "L2 or B" => format!("brake={does}"),
            "R1 / L1" => "gear_up=up;gear_down=down".into(),
            "R1" if does.starts_with("gear") => "gear_up=hi/lo".into(),
            "L1" => "gear_down=low".into(),
            "X" => format!("x1={does}"),
            "Y" => format!("x2={does}"),
            "B" if !brake => format!("x3={does}"),
            "L2" if !brake => format!("x4={does}"),
            _ => return None,
        })
    });
    parts.collect::<Vec<_>>().join(";")
}

impl Console {
    /// Loads an arcade `.zip`: every set and revision it may hold is ranked by its contents and
    /// the archives `source` reaches (its parent's, its BIOS's, and any other that holds one of
    /// its ROMs), and the complete ones are tried in that order, ROMs, disks and board, until one
    /// starts ([`cab_rom::rank_sets`]). `source` opens the set's disks too, which the board reads
    /// in place.
    ///
    /// # Errors
    /// Returns a player-facing error if the archive matches no supported set, or none of the
    /// sets it may hold can be loaded: which ROMs are missing from which set, or why each set
    /// that was tried failed.
    pub fn load(
        zip_bytes: &[u8],
        filename_hint: Option<&str>,
        source: &dyn RomSource,
        settings: CoreSettings,
    ) -> Result<Self, String> {
        let plans = rank_sets(zip_bytes, filename_hint, source)?;
        let mut tried = Vec::new();
        for plan in plans.iter().filter(|p| p.is_complete()) {
            match Self::load_plan(plan, zip_bytes, source, settings) {
                Ok(console) => return Ok(console),
                Err(why) => tried.push((plan.name().to_owned(), why)),
            }
        }
        Err(cab_rom::refusal(filename_hint, &plans, &tried))
    }

    fn load_plan(
        plan: &Plan,
        zip_bytes: &[u8],
        source: &dyn RomSource,
        settings: CoreSettings,
    ) -> Result<Self, String> {
        let desc = plan.desc();
        let identity = plan.identity().clone();
        let mut loaded = plan.load(zip_bytes, source)?;
        cab_rom::attach_disks(&mut loaded, disks_of(desc), source)?;
        let driver_cfg = settings.driver_config();
        let driver = cab_drivers::registry::create_driver(&loaded, &driver_cfg)?;
        let factory_nvram = ["eeprom", "nvram"].iter().any(|name| {
            loaded.region(name).is_some_and(|r| r.iter().any(|&b| b != 0x00 && b != 0xFF))
        });
        let load_warnings = loaded.warnings().to_vec();
        let modified = loaded.modified().map(str::to_owned);
        let borrowed = loaded.borrowed().to_vec();

        let mut console = Self {
            driver,
            canonical_id: identity.id.clone(),
            settings,
            frame_count: 0,
            start_hold_frames: 0,
            autofire: [Autofire::new(); 4],
            rotator: Rotator::new(),
            lp_state: [0; 2],
            filtered_audio: Vec::new(),
            pointer: PointerInput::default(),
            prev_pointer_xy: (0.0, 0.0),
            has_prev_pointer: false,
            triggers: [[0; 2]; 4],
            save_buf: Vec::new(),
            other_saves: Vec::new(),
            factory_nvram,
            guns: 0,
            aims: [GunAim::CENTRE; 4],
            aimed: [true, false, false, false],
            mouse_aims: false,
            own_sights: false,
            right_stick_only: [false; 4],
            left_is_pad: false,
            trigger_buttons: [0; 2],
            sight_buf: Vec::new(),
            identity,
            load_warnings,
            modified,
            borrowed,
        };
        console.guns = console.driver.light_guns().min(4);
        console.own_sights = console.driver.game_draws_sights();
        console.right_stick_only = std::array::from_fn(|p| console.driver.gun_right_stick_only(p));
        console.trigger_buttons =
            triggers_of(console.rom_set()).map(|b| b.map_or(0, |(bit, _)| bit));
        // Where the app gives the sticks only for the right one, the left one is the joystick.
        console.left_is_pad = console.driver.left_stick_is_pad()
            || !console.rom_set().uses_analog && console.guns == 0 && console.reads_right_stick();
        if console.settings.fast_boot {
            console.run_fast_boot();
        }
        console.refresh_save_buf();
        Ok(console)
    }

    /// Loads an arcade `.zip` directly from disk, resolving sibling parent/BIOS archives
    /// lazily from the same directory, and its disks from the folders named after the set.
    ///
    /// # Errors
    /// Returns an error if the file cannot be read or loaded.
    #[cfg(not(target_family = "wasm"))]
    pub fn load_file(path: &std::path::Path, settings: CoreSettings) -> Result<Self, String> {
        let bytes =
            std::fs::read(path).map_err(|e| format!("cannot read {}: {e}", path.display()))?;
        let hint = path.file_name().and_then(|n| n.to_str());
        let dir = path.parent().unwrap_or_else(|| std::path::Path::new("."));
        let source = DirRomSource::new(dir);
        Self::load(&bytes, hint, &source, settings)
    }

    /// Returns the static ROM set descriptor of the active board.
    #[inline]
    #[must_use]
    pub fn rom_set(&self) -> &'static RomSetDesc {
        self.driver.rom_set()
    }

    /// The set or revision that was loaded: MAME's name for it and its title.
    #[must_use]
    pub fn identity(&self) -> &RomIdentity {
        &self.identity
    }

    /// The ROMs whose copy differs from the dump the set lists: the game was loaded with them.
    #[must_use]
    pub fn load_warnings(&self) -> &[String] {
        &self.load_warnings
    }

    /// What the game is a modified version of, and how many ROMs differ, when it is one (a hack).
    #[must_use]
    pub fn modified(&self) -> Option<&str> {
        self.modified.as_deref()
    }

    /// The archives besides the set's own, its parent's and BIOS's that ROMs were read from.
    #[must_use]
    pub fn borrowed_archives(&self) -> &[String] {
        &self.borrowed
    }

    /// Returns the canonical 40-hex parent set ID matching `cabemu-lab` and `forge-c`.
    #[inline]
    #[must_use]
    pub fn canonical_id(&self) -> &str {
        &self.canonical_id
    }

    /// Returns the human-readable board hardware summary.
    #[must_use]
    pub fn hardware_summary(&self) -> String {
        self.driver.hardware_summary()
    }

    /// Returns the active [`CoreSettings`].
    #[inline]
    #[must_use]
    pub const fn settings(&self) -> &CoreSettings {
        &self.settings
    }

    /// Updates live-changeable settings and forwards hardware changes to the active driver.
    pub fn set_settings(&mut self, settings: CoreSettings) {
        let lowpass_turned_off = self.settings.arcade_lowpass && !settings.arcade_lowpass;
        let turbo_turned_off =
            !self.settings.autofire_rate.is_off() && settings.autofire_rate.is_off();
        self.settings = settings;
        if lowpass_turned_off {
            self.lp_state = [0; 2];
            self.filtered_audio.clear();
            self.filtered_audio.shrink_to_fit();
        }
        if turbo_turned_off {
            for af in &mut self.autofire {
                af.reset();
            }
        }
        self.driver.apply_config(&self.settings.driver_config());
        self.refresh_save_buf();
    }

    /// Supplies raw pointer coordinates from the host (scaled by `analog_sensitivity_pct`).
    pub fn set_pointer(&mut self, x: f32, y: f32, left: bool, right: bool, on_screen: bool) {
        let scale = f32::from(self.settings.analog_sensitivity_pct) / 100.0;
        let (dx, dy) = if self.has_prev_pointer && on_screen {
            ((x - self.prev_pointer_xy.0) * scale, (y - self.prev_pointer_xy.1) * scale)
        } else {
            (0.0, 0.0)
        };
        self.prev_pointer_xy = (x, y);
        self.has_prev_pointer = on_screen;
        self.pointer = PointerInput { x, y, dx, dy, left, right, on_screen };
    }

    /// Supplies per-player analog trigger pressures `[L2, R2]` (`0..=255`) from the host.
    pub fn set_triggers(&mut self, triggers: [[u8; 2]; 4]) {
        self.triggers = triggers;
    }

    /// Resets the emulated arcade board (preserving NVRAM and running Fast Boot if enabled).
    pub fn reset(&mut self) {
        self.driver.reset();
        self.frame_count = 0;
        self.start_hold_frames = 0;
        for af in &mut self.autofire {
            af.reset();
        }
        self.lp_state = [0; 2];
        self.filtered_audio.clear();
        self.has_prev_pointer = false;
        self.triggers = [[0; 2]; 4];
        if self.settings.fast_boot {
            self.run_fast_boot();
        }
    }

    fn run_fast_boot(&mut self) {
        let warmup = self.driver.fast_boot_frames();
        if warmup == 0 {
            return;
        }
        let blank = FrameInput {
            dip_a: self.settings.dip_a,
            dip_b: self.settings.dip_b,
            ..FrameInput::default()
        };
        for _ in 0..warmup {
            self.driver.step_frame(&blank, false, false);
        }
    }

    /// Advances the console by one frame with full video and audio rendering.
    pub fn step_frame(&mut self, input: &RawInput) {
        self.step_frame_opts(input, true, true);
    }

    /// Advances the console by one frame with explicit video/audio toggles (for headless benchmarks/lab).
    pub fn step_frame_opts(&mut self, input: &RawInput, render_video: bool, render_audio: bool) {
        let mut pads = [ArcadePad::default(); 4];
        let mut triggers = [[0u8; 2]; 4];
        for p in 0..4 {
            let raw_bits = input.buttons[p];
            let mut bits = raw_bits;
            if self.settings.button_macros {
                bits = apply_macros_consuming(bits, &MACRO_BINDINGS);
            } else {
                // When fighting-game macros are off (default), L2 (bit 13) and R2 (bit 14)
                // forward smooth analog trigger pressure (or full 255 on digital-only hosts).
                let l2 = if self.triggers[p][0] > 0 {
                    self.triggers[p][0]
                } else if (raw_bits & (1 << 13)) != 0 {
                    255
                } else {
                    0
                };
                let r2 = if self.triggers[p][1] > 0 {
                    self.triggers[p][1]
                } else if (raw_bits & (1 << 14)) != 0 {
                    255
                } else {
                    0
                };
                triggers[p] = [l2, r2];
                for (pulled, button) in [r2, l2].into_iter().zip(self.trigger_buttons) {
                    if pulled >= PULLED {
                        bits |= button;
                    }
                }
            }
            if !self.settings.autofire_rate.is_off() {
                bits =
                    self.autofire[p].apply(bits, ACTION_BUTTON_MASK, self.settings.autofire_rate);
            }
            // Lower 13 bits map 1-to-1 to ArcadePad (UP..SERVICE).
            pads[p] = ArcadePad((bits & 0x1FFF) as u16);
        }

        let service_active = self.evaluate_service_input(pads[0]);
        if service_active {
            pads[0].0 |= ArcadePad::SERVICE | ArcadePad::TEST;
        }

        let axes = if self.settings.analog_sensitivity_pct == 100 {
            input.axes
        } else {
            let pct = i32::from(self.settings.analog_sensitivity_pct);
            let mut scaled = [[0i16; 4]; 4];
            for p in 0..4 {
                for a in 0..4 {
                    let v = (i32::from(input.axes[p][a]) * pct) / 100;
                    scaled[p][a] = v.clamp(-32767, 32767) as i16;
                }
            }
            scaled
        };

        let guns = if self.guns > 0 {
            self.aim_guns(&pads, &input.axes, &triggers)
        } else {
            [GunInput::default(); 4]
        };
        let mut frame_input = FrameInput {
            pads,
            axes,
            triggers,
            pointer: self.pointer,
            guns,
            drive: self.settings.drive_tuning(),
            dip_a: self.settings.dip_a,
            dip_b: self.settings.dip_b,
            service_active,
        };
        if self.left_is_pad {
            for p in 0..4 {
                frame_input.pads[p].0 |= frame_input.left_stick_as_pad(p).0;
            }
        }
        if self.settings.right_stick_shoots {
            let set = self.driver.rom_set();
            if twin_aim::has(set)
                && let Some(ram) = self.driver.system_ram()
            {
                twin_aim::apply(set, ram, &mut frame_input);
            }
        }
        self.driver.step_frame(&frame_input, render_video, render_audio);
        self.frame_count = self.frame_count.wrapping_add(1);
        // Clear one-frame pointer delta after delivery.
        self.pointer.dx = 0.0;
        self.pointer.dy = 0.0;

        if render_audio && self.settings.arcade_lowpass {
            let raw = self.driver.audio_samples();
            AudioMixer::apply_lowpass_into(&mut self.lp_state, raw, &mut self.filtered_audio);
        }
        self.refresh_save_buf();
    }

    /// Aims each gun for this frame and reads its buttons. The mouse sets player 1's aim when it
    /// moves or clicks on the picture, and the aim stays there until a stick is pushed; otherwise
    /// the stick's position is the aim, the centre when it rests.
    fn aim_guns(
        &mut self,
        pads: &[ArcadePad; 4],
        axes: &[[i16; 4]; 4],
        triggers: &[[u8; 2]; 4],
    ) -> [GunInput; 4] {
        let angle = self.output_angle();
        let ptr = self.pointer;
        let tuning = StickTuning {
            dead_zone_pct: self.settings.gun_dead_zone_pct,
            edge_pct: self.settings.gun_edge_pct,
        };
        let mut out = [GunInput::default(); 4];
        for p in 0..self.guns {
            let aim = &mut self.aims[p];
            let mouse_moved = p == 0
                && ptr.on_screen
                && (ptr.dx != 0.0 || ptr.dy != 0.0 || ptr.left || ptr.right);
            if mouse_moved {
                aim.point_at(ptr.x, ptr.y);
                self.mouse_aims = true;
            } else if aim.follow_stick(
                if self.right_stick_only[p] { [0, 0, axes[p][2], axes[p][3]] } else { axes[p] },
                tuning,
            ) {
                self.aimed[p] = true;
                if p == 0 {
                    self.mouse_aims = false;
                }
            } else if !(p == 0 && self.mouse_aims) {
                *aim = GunAim::CENTRE;
            }
            let mouse = (p == 0).then_some((ptr.left, ptr.right));
            out[p] = GunInput::buttons(aim.native(angle), pads[p], triggers[p], mouse);
            self.aimed[p] |= out[p].fire;
        }
        out
    }

    fn output_angle(&self) -> RotationAngle {
        let native = self.driver.rom_set().screen.orientation;
        self.settings.rotation.effective_angle(native)
    }

    fn evaluate_service_input(&mut self, p1: ArcadePad) -> bool {
        match self.settings.service_input {
            ServiceInputMode::ServiceButton => {
                self.start_hold_frames = 0;
                p1.has(ArcadePad::SERVICE)
            }
            ServiceInputMode::HoldStart => {
                if p1.has(ArcadePad::START) {
                    self.start_hold_frames = self.start_hold_frames.saturating_add(1);
                } else {
                    self.start_hold_frames = 0;
                }
                self.start_hold_frames >= HOLD_START_SERVICE_FRAMES
            }
            ServiceInputMode::CoinPlusStart => {
                self.start_hold_frames = 0;
                p1.has(ArcadePad::COIN | ArcadePad::START)
            }
            ServiceInputMode::Off => {
                self.start_hold_frames = 0;
                false
            }
        }
    }

    /// Returns the output `(width, height, rgba_bytes)` after applying the active [`RotationMode`].
    ///
    /// Zero-copy when the effective rotation angle is `0` degrees (`Horizontal` or `TATE`).
    /// With the Crosshair setting on, each light gun's sight is drawn over a copy of the picture;
    /// the board's own picture is never changed.
    pub fn video_output(&mut self) -> (u32, u32, &[u8]) {
        let angle = self.output_angle();
        let frame = self.driver.video_frame();
        let (w, h, rgba) = self.rotator.transform(frame.rgba, frame.width, frame.height, angle);
        if self.guns == 0 || self.own_sights || !self.settings.crosshair {
            return (w, h, rgba);
        }
        self.sight_buf.clear();
        self.sight_buf.extend_from_slice(rgba);
        for p in 0..self.guns {
            if !self.aimed[p] || (p == 0 && self.mouse_aims) {
                continue;
            }
            let aim = self.aims[p];
            let at = GunInput { x: aim.x(), y: aim.y(), ..GunInput::default() };
            draw_sight(&mut self.sight_buf, w, h, at.pixel_x(w), at.pixel_y(h), p);
        }
        (w, h, &self.sight_buf)
    }

    /// How the loaded game is played on a gamepad, for the menu: the board's own hints (driving
    /// games), or else the gun layout on a board with guns, or else the standard layout; then
    /// coin and start.
    #[must_use]
    pub fn control_hints(&self) -> Vec<ControlHint> {
        let mut hints = self.driver.control_hints();
        if hints.is_empty() {
            let buttons = self.rom_set().buttons;
            hints = if self.guns > 0 {
                cab_drivers::gun::hints(self.right_stick_only[0], buttons >= 2)
            } else {
                standard_hints(buttons)
            };
            if self.guns == 0 && self.reads_right_stick() {
                let parent = self.rom_set().canonical_parent();
                let twin = TWIN_STICKS.contains(&parent);
                let does = if twin {
                    "second joystick"
                } else if twin_aim::has(self.rom_set()) || SHOOTS_WITH_STICK == parent {
                    "shoot that way"
                } else {
                    "aim"
                };
                let pulls = triggers_of(self.rom_set());
                let pulls = ["R2", "L2"].into_iter().zip(pulls);
                let pulls = pulls.filter_map(|(name, does)| Some((name, does?.1)));
                let more = std::iter::once(("Right stick", does)).chain(pulls);
                let at = 1.min(hints.len());
                hints.splice(at..at, more);
            }
        }
        hints.extend(COIN_START_HINTS);
        hints
    }

    /// **What the loaded game is played with**, for controls on a touch screen, as forge's
    /// `Console::controller` has it: `gun`, `drive`, `drive-gun`, `twin` or `aim`, with the controls that it
    /// has of those, or else how many buttons, and whether it reads a stick's way.
    #[must_use]
    pub fn controller(&self) -> String {
        let set = self.rom_set();
        if self.has_driving_controls() {
            let gun = if self.right_stick_only[0] { "-gun" } else { "" };
            return format!("drive{gun};{}", drive_parts(&self.driver.control_hints()));
        }
        if self.guns > 0 {
            return format!("gun;{}", if set.buttons >= 2 { "second" } else { "" });
        }
        if TWIN_STICKS.contains(&set.canonical_parent()) {
            return "twin".into();
        }
        if let Some(with) = aims_with(set) {
            return format!("aim;{with}");
        }
        let analog = set.uses_pointer || set.uses_analog;
        format!("{}{}", set.buttons.min(6), if analog { "-analog" } else { "" })
    }

    /// Whether the loaded game reads a gamepad's sticks and triggers: an analog board, light guns, or
    /// a right stick of its own. The app gives them to no other, and the left one is the D-pad there.
    #[must_use]
    pub fn uses_sticks(&self) -> bool {
        self.rom_set().uses_analog || self.guns > 0 || self.reads_right_stick()
    }

    fn reads_right_stick(&self) -> bool {
        let set = self.rom_set();
        TWIN_STICKS.contains(&set.canonical_parent()) || aims_with(set).is_some()
    }

    /// Whether the loaded game plays on the driving layout (its hints start with steering).
    #[must_use]
    pub fn has_driving_controls(&self) -> bool {
        self.driver.control_hints().first() == Some(&cab_drivers::drive::STEER_HINT)
    }

    /// How many light guns the loaded set has (`0` for none).
    #[inline]
    #[must_use]
    pub const fn light_guns(&self) -> usize {
        self.guns
    }

    /// Player `player`'s aim, in the picture the player sees.
    #[must_use]
    pub fn gun_aim(&self, player: usize) -> GunAim {
        self.aims[player & 3]
    }

    /// Returns the display aspect ratio: `4:3` landscape or `3:4` vertical upright for one monitor,
    /// and wider or taller for a cabinet with several ([`ArcadeDriver::monitors`]).
    #[must_use]
    pub fn display_aspect(&self) -> f64 {
        let one =
            Rotator::aspect_ratio(self.driver.rom_set().screen.orientation, self.settings.rotation);
        let (across, down) = self.driver.monitors();
        let shape = f64::from(across) / f64::from(down);
        if one >= 1.0 { one * shape } else { one / shape }
    }

    /// Returns the native vertical refresh rate in Hz.
    #[inline]
    #[must_use]
    pub fn frame_rate(&self) -> f64 {
        self.driver.rom_set().screen.refresh_hz
    }

    /// Returns the audio sample rate in Hz.
    #[inline]
    #[must_use]
    pub fn audio_sample_rate(&self) -> u32 {
        self.driver.audio_sample_rate()
    }

    /// Returns interleaved stereo `i16` PCM samples for the last frame.
    #[inline]
    #[must_use]
    pub fn audio_samples(&self) -> &[i16] {
        if self.settings.arcade_lowpass {
            &self.filtered_audio
        } else {
            self.driver.audio_samples()
        }
    }

    /// Converts the current rotated RGBA8888 frame to packed RGB888 (used by `cabemu-lab`).
    #[must_use]
    pub fn picture_rgb(&self) -> (u32, u32, Vec<u8>) {
        let native = self.driver.rom_set().screen.orientation;
        let angle = self.settings.rotation.effective_angle(native);
        let frame = self.driver.video_frame();
        let mut rot = Rotator::new();
        let (w, h, rgba) = rot.transform(frame.rgba, frame.width, frame.height, angle);
        let mut rgb = Vec::with_capacity((w as usize) * (h as usize) * 3);
        for px in rgba.as_chunks::<4>().0 {
            rgb.extend_from_slice(&px[0..3]);
        }
        (w, h, rgb)
    }

    /// Total frames stepped since boot or reset.
    #[inline]
    #[must_use]
    pub const fn frame_count(&self) -> u64 {
        self.frame_count
    }

    /// Optional primary work RAM slice for memory inspection and dev hashing.
    pub fn system_ram(&mut self) -> Option<&mut [u8]> {
        self.driver.system_ram()
    }

    /// Optional primary work RAM of a 16-bit board kept as words.
    #[must_use]
    pub fn system_ram_words(&self) -> Option<&[u16]> {
        self.driver.system_ram_words()
    }

    /// Work RAM in address order: `system_ram`, else the words high byte first (68000 order).
    pub fn work_ram(&mut self) -> Option<std::borrow::Cow<'_, [u8]>> {
        if self.driver.system_ram().is_some() {
            return self.driver.system_ram().map(|r| std::borrow::Cow::Borrowed(&*r));
        }
        let words = self.driver.system_ram_words()?;
        Some(std::borrow::Cow::Owned(words.iter().flat_map(|w| w.to_be_bytes()).collect()))
    }

    /// Passes an external firmware/BIOS dump override to the active driver (`--features firmware`).
    pub fn set_firmware_override(&mut self, bytes: Vec<u8>) {
        self.driver.set_firmware_override(bytes);
    }

    fn refresh_save_buf(&mut self) {
        let nvram = if self.settings.save_nvram { self.driver.nvram() } else { None };
        let hiscore =
            if self.settings.save_hiscores { self.driver.hiscore_snapshot() } else { None };
        if nvram.is_none() && hiscore.is_none() {
            self.save_buf.clear();
            return;
        }
        let nv = nvram.unwrap_or(&[]);
        let hi = hiscore.as_deref().unwrap_or(&[]);
        self.save_buf.clear();
        self.save_buf.extend_from_slice(SAVE_MAGIC);
        self.save_buf.push(1 + self.other_saves.len() as u8);
        put_block(&mut self.save_buf, self.driver.rom_set().shortname.as_bytes());
        self.save_buf.extend_from_slice(&(8 + nv.len() as u32 + hi.len() as u32).to_le_bytes());
        put_block(&mut self.save_buf, nv);
        put_block(&mut self.save_buf, hi);
        for (name, part) in &self.other_saves {
            put_block(&mut self.save_buf, name.as_bytes());
            put_block(&mut self.save_buf, part);
        }
    }

    /// Returns the persistent battery/NVRAM (+ optional high-score) save slice, or `None` when disabled.
    #[must_use]
    pub fn battery(&self) -> Option<&[u8]> {
        if self.save_buf.is_empty() { None } else { Some(&self.save_buf) }
    }

    /// Restores this set's NVRAM (+ optional high scores) from a save on disk, and keeps what
    /// other sets of the game have there. A version 1 save does not say which set wrote it: a
    /// set with factory NVRAM starts from that instead.
    pub fn load_battery(&mut self, data: &[u8]) -> bool {
        if let Some(rest) = data.strip_prefix(SAVE_MAGIC) {
            let Some(parts) = read_parts(rest) else { return false };
            let own = self.driver.rom_set().shortname;
            let part = match parts.iter().find(|(name, _)| name == own) {
                Some((_, bytes)) => match SavePart::read(bytes) {
                    Some(part) => Some(part),
                    None => return false,
                },
                None => None,
            };
            self.other_saves = parts
                .iter()
                .filter(|(name, _)| name != own)
                .take(usize::from(u8::MAX) - 1)
                .map(|(name, bytes)| (name.clone(), bytes.to_vec()))
                .collect();
            if let Some(part) = part {
                self.load_part(&part);
            }
            self.refresh_save_buf();
            return true;
        }
        if let Some(rest) = data.strip_prefix(SAVE_MAGIC_V1) {
            let Some(part) = SavePart::read(rest) else { return false };
            if self.factory_nvram && !part.nvram.is_empty() {
                self.other_saves = vec![(String::new(), rest.to_vec())];
            } else {
                self.load_part(&part);
            }
            self.refresh_save_buf();
            return true;
        }
        // Raw legacy NVRAM fallback.
        if self.settings.save_nvram && !data.is_empty() {
            self.driver.load_nvram(data);
            self.refresh_save_buf();
            return true;
        }
        false
    }

    fn load_part(&mut self, part: &SavePart<'_>) {
        if self.settings.save_nvram && !part.nvram.is_empty() {
            self.driver.load_nvram(part.nvram);
        }
        if self.settings.save_hiscores && !part.hiscore.is_empty() {
            self.driver.load_hiscore(part.hiscore);
        }
    }

    /// Serializes the entire machine state into a deterministic `forge-state` byte stream.
    #[must_use]
    pub fn save_state(&mut self) -> Vec<u8> {
        let mut io = StateIo::save();
        self.state(&mut io);
        io.into_bytes()
    }

    /// Validates and restores a previously saved `forge-state` byte stream.
    ///
    /// # Errors
    /// Returns an error without corrupting live state if the stream is truncated,
    /// belongs to a different board driver, or fails section version validation.
    pub fn load_state(&mut self, bytes: &[u8]) -> Result<(), String> {
        let tags = forge_state::check(bytes)?;
        if tags.len() < 2 || tags[0] != *b"CORE" || tags[1] != *b"DRVR" {
            return Err("invalid cabemu savestate: missing CORE/DRVR sections".into());
        }
        // Pre-validate driver_id from CORE section before mutating live state.
        let mut probe_io = StateIo::load(bytes.to_vec());
        let mut saved_driver = String::new();
        probe_io.section(*b"CORE", CORE_VERSION, |io, _| {
            saved_driver.state(io);
        });
        if let Some(why) = probe_io.failed() {
            return Err(format!("invalid cabemu savestate header: {why}"));
        }
        let expected_driver = self.driver.rom_set().driver_id;
        if saved_driver != expected_driver {
            return Err(format!(
                "savestate is for driver '{saved_driver}', active board is '{expected_driver}'"
            ));
        }

        let mut io = StateIo::load(bytes.to_vec());
        self.state(&mut io);
        if let Some(why) = io.failed() {
            return Err(format!("savestate load failed: {why}"));
        }
        self.filtered_audio.clear();
        self.refresh_save_buf();
        Ok(())
    }
}

/// The version of the `CORE` savestate section: 2 adds the aims, 3 the light-gun stick tuning,
/// 4 the driving tuning.
const CORE_VERSION: u32 = 4;

impl Stateful for Console {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"CORE", CORE_VERSION, |io, version| {
            let mut driver_id = self.driver.rom_set().driver_id.to_owned();
            driver_id.state(io);
            self.frame_count.state(io);
            self.start_hold_frames.state(io);
            for af in &mut self.autofire {
                let mut f = af.save_state();
                f.state(io);
                if io.loading() {
                    af.load_state(f);
                }
            }
            self.lp_state.state(io);
            self.settings.state(io);
            if version >= 2 {
                for aim in &mut self.aims {
                    aim.state(io);
                }
            } else if io.loading() {
                self.aims = [GunAim::CENTRE; 4];
            }
            if version >= 3 {
                self.settings.gun_dead_zone_pct.state(io);
                self.settings.gun_edge_pct.state(io);
            } else if io.loading() {
                let tuning = StickTuning::default();
                self.settings.gun_dead_zone_pct = tuning.dead_zone_pct;
                self.settings.gun_edge_pct = tuning.edge_pct;
            }
            if version >= 4 {
                let mut tuning = self.settings.drive_tuning();
                tuning.state(io);
                self.settings.steer_dead_zone_pct = tuning.steer_dead_zone_pct;
                self.settings.steer_range_pct = tuning.steer_range_pct;
                self.settings.pedal_dead_zone_pct = tuning.pedal_dead_zone_pct;
            } else if io.loading() {
                let tuning = DriveTuning::default();
                self.settings.steer_dead_zone_pct = tuning.steer_dead_zone_pct;
                self.settings.steer_range_pct = tuning.steer_range_pct;
                self.settings.pedal_dead_zone_pct = tuning.pedal_dead_zone_pct;
            }
        });
        io.section(*b"DRVR", 1, |io, _| {
            self.driver.state(io);
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cab_drivers::test_board::synthetic_test_zip;

    #[test]
    fn a_driving_game_names_what_it_has() {
        use cab_drivers::drive::{Shifter, hints};
        let parts =
            |shifter, brake, extras: &[&'static str]| drive_parts(&hints(shifter, brake, extras));
        assert_eq!(parts(Shifter::None, false, &[]), "");
        assert_eq!(
            parts(Shifter::LowHigh, true, &["turbo"]),
            "brake=brake;gear_up=hi/lo;gear_down=low;x1=turbo"
        );
        assert_eq!(
            parts(Shifter::UpDown, false, &["guns", "missiles", "oil", "smoke"]),
            "gear_up=up;gear_down=down;x1=guns;x2=missiles;x3=oil;x4=smoke"
        );
        let find =
            |name| cab_drivers::registry::find_rom_set(name).unwrap_or_else(|| panic!("{name}"));
        let fire_and_second = [Some((1 << 4, "fire")), Some((1 << 5, "button 2"))];
        assert_eq!(triggers_of(find("hbarrel")), fire_and_second);
        assert_eq!(triggers_of(find("tutankhm")), [Some((1 << 6, "flash")), None]);
        assert_eq!(triggers_of(find("pacman")), [None, None]);
        assert_eq!(triggers_of(find("ikari3u")), fire_and_second);
        for set in PLAIN_JOYSTICKS {
            assert!(AIMS.iter().any(|(game, _)| *game == find(set).canonical_parent()), "{set}");
            assert_eq!(aims_with(find(set)), None, "{set}");
        }
        for set in TWIN_STICKS.into_iter().chain(AIMS.map(|(set, _)| set)) {
            assert!(cab_drivers::registry::find_rom_set(set).is_some(), "{set}");
        }
    }

    #[test]
    fn synthetic_test_board_boots_steps_deterministically_and_rotates_tate() {
        let zip = synthetic_test_zip();
        let mut a =
            Console::load(&zip, Some("cabtest.zip"), &EmptyRomSource, CoreSettings::default())
                .unwrap();
        let mut b =
            Console::load(&zip, Some("cabtest.zip"), &EmptyRomSource, CoreSettings::default())
                .unwrap();

        let input = RawInput { buttons: [(1 << 3) | (1 << 4), 0, 0, 0], axes: [[0; 4]; 4] };
        for _ in 0..10 {
            a.step_frame(&input);
            b.step_frame(&input);
        }
        let (wa, ha, fa) = a.video_output();
        let (wb, hb, fb) = b.video_output();
        assert_eq!((wa, ha), (320, 224));
        assert_eq!((wa, ha), (wb, hb));
        assert_eq!(fa, fb);
        assert_eq!(a.audio_samples(), b.audio_samples());
        assert!(a.audio_samples().iter().any(|&s| s != 0), "BTN1 should produce test tone");

        // Vertical test set auto-rotates 288x224 -> 224x288, while TATE stays unrotated 288x224.
        let mut vert =
            Console::load(&zip, Some("cabtest_v.zip"), &EmptyRomSource, CoreSettings::default())
                .unwrap();
        vert.step_frame(&RawInput::default());
        let (vw, vh, _) = vert.video_output();
        assert_eq!((vw, vh), (224, 288));
        assert!((vert.display_aspect() - 3.0 / 4.0).abs() < 1e-6);

        let mut tate = *vert.settings();
        tate.rotation = RotationMode::Tate;
        vert.set_settings(tate);
        let (tw, th, _) = vert.video_output();
        assert_eq!((tw, th), (288, 224));
        assert!((vert.display_aspect() - 4.0 / 3.0).abs() < 1e-6);
    }

    #[test]
    fn the_saved_layout_of_core_is_stable_and_reload_matches_continuous_run() {
        let zip = synthetic_test_zip();
        let mut a =
            Console::load(&zip, Some("cabtest.zip"), &EmptyRomSource, CoreSettings::default())
                .unwrap();

        let mut probe = StateIo::probe();
        a.state(&mut probe);
        assert!(probe.shape().starts_with("COREv4{blob,8,2,4,4,4,4,4,4,"));
        assert!(probe.shape().contains(",1,1,1,1,1,}DRVRv1"));
        assert!(probe.shape().contains("DRVRv1{TESTv1{SCHDv1{"));

        let input =
            RawInput { buttons: [(1 << 3) | (1 << 4) | (1 << 11), 0, 0, 0], axes: [[0; 4]; 4] };
        for _ in 0..8 {
            a.step_frame(&input);
        }
        let saved = a.save_state();

        let mut b =
            Console::load(&zip, Some("cabtest.zip"), &EmptyRomSource, CoreSettings::default())
                .unwrap();
        b.load_state(&saved).unwrap();

        for _ in 0..8 {
            a.step_frame(&input);
            b.step_frame(&input);
        }
        assert_eq!(a.video_output().2, b.video_output().2);
        assert_eq!(a.audio_samples(), b.audio_samples());
    }

    #[test]
    fn nvram_and_hiscore_persistence_roundtrips_and_respects_toggles() {
        let zip = synthetic_test_zip();
        let mut settings =
            CoreSettings { save_nvram: true, save_hiscores: true, ..CoreSettings::default() };
        let mut c1 = Console::load(&zip, Some("cabtest.zip"), &EmptyRomSource, settings).unwrap();
        // Insert 2 coins across alternating frames.
        c1.step_frame(&RawInput { buttons: [1 << 11, 0, 0, 0], axes: [[0; 4]; 4] });
        c1.step_frame(&RawInput::default());
        c1.step_frame(&RawInput { buttons: [1 << 11, 0, 0, 0], axes: [[0; 4]; 4] });
        let saved = c1.battery().expect("NVRAM + hiscore save should be present").to_vec();

        let mut c2 = Console::load(&zip, Some("cabtest.zip"), &EmptyRomSource, settings).unwrap();
        assert!(c2.load_battery(&saved));
        assert_eq!(c2.battery().unwrap(), saved.as_slice());

        // Disabling both NVRAM and high scores disables battery persistence cleanly.
        settings.save_nvram = false;
        settings.save_hiscores = false;
        c2.set_settings(settings);
        assert!(c2.battery().is_none());
    }

    /// Splits a version 2 save into its parts, by set.
    fn parts_of(save: &[u8]) -> Vec<(String, Vec<u8>)> {
        let parts = read_parts(save.strip_prefix(SAVE_MAGIC).unwrap()).unwrap();
        parts.into_iter().map(|(name, part)| (name, part.to_vec())).collect()
    }

    #[test]
    fn a_save_keeps_each_sets_nvram_apart() {
        let zip = synthetic_test_zip();
        let load = || {
            let settings = CoreSettings { save_nvram: true, ..CoreSettings::default() };
            Console::load(&zip, Some("cabtest.zip"), &EmptyRomSource, settings).unwrap()
        };
        let mut played = load();
        played.step_frame(&RawInput { buttons: [1 << 11, 0, 0, 0], axes: [[0; 4]; 4] });
        let own = parts_of(played.battery().unwrap()).remove(0);
        let fresh = parts_of(load().battery().unwrap()).remove(0);
        assert_ne!(own.1, fresh.1, "the coin should be in the NVRAM");

        // What another set wrote is not loaded, and is still there after this one saves.
        let mut save = SAVE_MAGIC.to_vec();
        save.push(1);
        put_block(&mut save, b"cabtest_other");
        put_block(&mut save, &own.1);
        let mut console = load();
        assert!(console.load_battery(&save));
        let other = ("cabtest_other".to_owned(), own.1.clone());
        assert_eq!(parts_of(console.battery().unwrap()), [fresh.clone(), other.clone()]);

        // With both there, in any order, each set gets its own.
        save[SAVE_MAGIC.len()] = 2;
        put_block(&mut save, own.0.as_bytes());
        put_block(&mut save, &own.1);
        assert!(console.load_battery(&save));
        assert_eq!(parts_of(console.battery().unwrap()), [own.clone(), other]);

        // A save that is cut short changes nothing.
        let before = console.battery().unwrap().to_vec();
        assert!(!console.load_battery(&save[..save.len() - 1]));
        assert_eq!(console.battery().unwrap(), before);

        // Version 1 names no set: it is used only where the set has no factory NVRAM.
        let v1 = [SAVE_MAGIC_V1.as_slice(), &own.1].concat();
        let mut console = load();
        assert!(console.load_battery(&v1));
        assert_eq!(parts_of(console.battery().unwrap()), std::slice::from_ref(&own));
        let mut console = load();
        console.factory_nvram = true;
        assert!(console.load_battery(&v1));
        assert_eq!(parts_of(console.battery().unwrap()), [fresh, (String::new(), own.1)]);
    }

    #[test]
    fn analog_triggers_forward_when_macros_are_off_and_yield_when_macros_are_on() {
        let zip = synthetic_test_zip();
        let mut console =
            Console::load(&zip, Some("cabtest.zip"), &EmptyRomSource, CoreSettings::default())
                .unwrap();

        // Analog triggers set via set_triggers survive stepping while button_macros is Off.
        console.set_triggers([[64, 200], [0, 0], [0, 0], [0, 0]]);
        console.step_frame(&RawInput { buttons: [1 << 14, 0, 0, 0], axes: [[0; 4]; 4] });
        assert_eq!(console.triggers[0], [64, 200]);

        // Enabling button_macros turns bit 13 (L2) into 3P (BTN1|BTN2|BTN3) and triggers test tone.
        let mut macro_settings = *console.settings();
        macro_settings.button_macros = true;
        console.set_settings(macro_settings);
        console.step_frame(&RawInput { buttons: [1 << 13, 0, 0, 0], axes: [[0; 4]; 4] });
        assert!(
            console.audio_samples().iter().any(|&s| s != 0),
            "L2 macro_3p should assert BTN1 when button_macros is enabled"
        );
    }

    #[test]
    fn a_gun_aims_where_the_stick_points_is_kept_in_savestates_and_its_sight_drawn_on_a_copy() {
        let zip = synthetic_test_zip();
        let mut a =
            Console::load(&zip, Some("cabtest.zip"), &EmptyRomSource, CoreSettings::default())
                .unwrap();
        a.guns = 1;
        let right = RawInput { buttons: [0; 4], axes: [[32_767, 0, 0, 0], [0; 4], [0; 4], [0; 4]] };
        for _ in 0..4 {
            a.step_frame(&right);
        }
        let aim = a.gun_aim(0);
        assert_eq!((aim.x(), aim.y()), (AIM_ONE, AIM_ONE / 2));

        let (w, h, shown) = a.video_output();
        let shown = shown.to_vec();
        let raw = a.driver.video_frame().rgba.to_vec();
        assert_ne!(shown, raw, "the sight is drawn");
        let at = GunInput { x: aim.x(), y: aim.y(), ..GunInput::default() };
        let i = ((at.pixel_y(h) * w as i32 + at.pixel_x(w)) * 4) as usize;
        assert_eq!(shown[i..i + 3], [255, 255, 255]);
        let mut off = *a.settings();
        off.crosshair = false;
        a.set_settings(off);
        assert_eq!(a.video_output().2, raw.as_slice());

        let saved = a.save_state();
        let mut b =
            Console::load(&zip, Some("cabtest.zip"), &EmptyRomSource, CoreSettings::default())
                .unwrap();
        b.guns = 1;
        b.load_state(&saved).unwrap();
        assert_eq!(b.gun_aim(0), aim);
    }

    #[test]
    fn a_gun_kept_to_the_right_stick_ignores_the_left_one() {
        let zip = synthetic_test_zip();
        let mut c =
            Console::load(&zip, Some("cabtest.zip"), &EmptyRomSource, CoreSettings::default())
                .unwrap();
        c.guns = 1;
        c.right_stick_only[0] = true;
        let left = RawInput { buttons: [0; 4], axes: [[32_767, 0, 0, 0], [0; 4], [0; 4], [0; 4]] };
        c.step_frame(&left);
        assert_eq!(c.gun_aim(0), GunAim::CENTRE);
        let right =
            RawInput { buttons: [0; 4], axes: [[32_767, 0, -32_767, 0], [0; 4], [0; 4], [0; 4]] };
        c.step_frame(&right);
        assert_eq!((c.gun_aim(0).x(), c.gun_aim(0).y()), (0, AIM_ONE / 2));
    }
}
