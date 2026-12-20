//! The chips and boards with graphics and programs written here.

use std::collections::HashSet;

use cab_konami::konami::chips::K053936;
use cab_rom::{EmptyRomSource, LoadedRomSet, RomSetDesc, build_stored_zip, load_rom_set};
use forge_state::{StateIo, Stateful};

use super::games::{self, hyprduel_video};
use super::i4100::{Config, Effect, I4100, LAYER_WORDS, Model, gfx_rom};
use super::i4100_draw::Picture;
use super::{drivers, rom_sets};
use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput};

const W: usize = 320;
const H: usize = 224;

fn config(model: Model) -> Config {
    Config { model, buffered_sprites: false, ..hyprduel_video() }
}

/// A chip whose 4-bit tile `n` is all pen `n % 15`, with layer tile set entry 0 at tile 0.
fn chip() -> I4100 {
    let rom = (0..0x1_0000usize).map(|i| (i / 32 % 15) as u8 * 0x11).collect();
    let mut chip = I4100::new(config(Model::I4220), rom);
    chip.window = [0; 6];
    chip.write(0x7_88AC, 0, 0xFFFF);
    // Every layer shows nothing: solid tiles of pen 15.
    chip.vram.fill(0x800F);
    chip
}

fn draw(chip: &I4100) -> Picture {
    let mut pic = Picture::new(W, H, [392, 263]);
    pic.clear(chip, 0, H);
    pic.draw(chip, 0, H);
    pic
}

/// Writes a sprite of 8 x 8 and no zoom at `x`, `y`.
fn sprite(chip: &mut I4100, n: u32, x: u16, y: u16, order: u16, tile: u16, color: u16) {
    let words = [order << 11 | x, 0x1D << 10 | y, color << 4, tile];
    for (i, w) in (0..).zip(words) {
        chip.write(0x7_4000 + n * 8 + i * 2, w, 0xFFFF);
    }
    chip.sprite_count = chip.sprite_count.max(n as u16 + 1);
}

fn blit(rom: &[u8], layer: u16, to: u32) -> (I4100, Effect) {
    let mut chip = I4100::new(config(Model::I4220), rom.into());
    let to = to.to_be_bytes();
    let words =
        [0, layer, 0, 0, u16::from_be_bytes([to[0], to[1]]), u16::from_be_bytes([to[2], to[3]]), 0];
    let mut last = Effect::None;
    for (i, w) in (0..).zip(words) {
        last = chip.write(0x7_8840 + i * 2, w, 0xFFFF);
    }
    (chip, last)
}

#[test]
fn the_blitter_copies_counts_fills_skips_and_goes_down() {
    let rom = [
        0x3E, 0x11, 0x22, // two bytes
        0x7D, 0xFE, // three counting up from FE
        0xBE, 0x77, // two of the same
        0xFF, 0x3F, 0x99, // one passed over, then one byte
        0xC0, 0x3F, 0x55, // the start of the next row
        0x00,
    ];
    // Row 2, column 4 of layer 1, the high bytes.
    let (chip, effect) = blit(&rom, 1, 0x0002_0400);
    assert_eq!(effect, Effect::Blit);
    let row: Vec<u16> = chip.vram[0x204..0x20D].to_vec();
    assert_eq!(row, [0x1100, 0x2200, 0xFE00, 0xFF00, 0, 0x7700, 0x7700, 0, 0x9900]);
    assert_eq!(chip.vram[0x304], 0x5500);
    // Bit 7 of the place takes the low bytes.
    let (chip, _) = blit(&rom, 2, 0x0002_0480);
    assert_eq!(chip.vram[LAYER_WORDS + 0x204], 0x0011);
}

#[test]
fn a_blit_without_a_layer_changes_nothing_and_ends() {
    let (mut chip, effect) = blit(&[0x3F, 0x99, 0x00], 0, 0);
    assert_eq!(effect, Effect::Blit);
    assert!(chip.vram.iter().all(|&w| w == 0));
    chip.blit_done();
    assert_eq!(chip.requested, 1 << 2);
}

#[test]
fn a_blit_stream_without_an_end_stops() {
    assert_eq!(blit(&[0xC1; 64], 1, 0).1, Effect::Blit);
}

#[test]
fn graphics_roms_fill_a_64_bit_word_lane_by_lane() {
    let raw: Vec<u8> = (0..32).collect();
    let four = gfx_rom(&raw, 8, false);
    assert_eq!(four[..8], [0, 1, 8, 9, 16, 17, 24, 25]);
    assert_eq!(four[8..16], [2, 3, 10, 11, 18, 19, 26, 27]);
    let eight = gfx_rom(&raw, 4, true);
    assert_eq!(eight[..8], [0, 4, 8, 12, 16, 20, 24, 28]);
}

#[test]
fn the_nearer_layer_covers_and_the_lower_one_wins_a_tie() {
    let mut chip = chip();
    chip.background = 0x123;
    assert!(draw(&chip).pens.iter().all(|&p| p == 0x123));
    // Solid tiles: layer 0 pen 1, layer 1 pen 2, layer 2 pen 3.
    for l in 0..3 {
        chip.vram[l * LAYER_WORDS] = 0x8001 + l as u16;
    }
    assert_eq!(draw(&chip).pens[0], 1);
    chip.layer_priority = [2, 1, 1];
    assert_eq!(draw(&chip).pens[0], 2);
    chip.layer_priority = [2, 2, 1];
    let pens = draw(&chip).pens;
    assert_eq!((pens[0], pens[7], pens[8]), (3, 3, 0x123));
}

#[test]
fn a_layer_wraps_inside_its_window() {
    let mut chip = chip();
    // The window starts at tile 10, 20 of the map and is 64 x 32 tiles.
    chip.window[..2].copy_from_slice(&[20 * 8, 10 * 8]);
    chip.scroll[..2].copy_from_slice(&[20 * 8, 10 * 8]);
    chip.vram[20 * 256 + 10] = 0x8001;
    chip.vram[20 * 256 + 10 + 63] = 0x8002;
    assert_eq!(draw(&chip).pens[0], 1);
    // A pixel further left shows the window's last column.
    chip.scroll[1] -= 1;
    let pens = draw(&chip).pens;
    assert_eq!((pens[0], pens[1]), (2, 1));
}

#[test]
fn tiles_turn_around_both_ways() {
    let mut chip = chip();
    // Tile 1's first pixel is pen 9, the rest pen 1.
    chip.pens[64] = 9;
    chip.kinds[1] = 0;
    let at = |code: u16| {
        let mut chip = I4100::new(config(Model::I4220), chip.rom.clone());
        chip.pens.copy_from_slice(&self::chip().pens);
        chip.pens[64] = 9;
        chip.vram.fill(0x800F);
        chip.vram[0] = code;
        draw(&chip).pens.iter().position(|&p| p == 9)
    };
    assert_eq!(at(0x0001), Some(0));
    assert_eq!(at(0x4001), Some(7));
    assert_eq!(at(0x2001), Some(7 * W));
    assert_eq!(at(0x6001), Some(7 * W + 7));
}

#[test]
fn the_first_sprite_of_an_order_stays_in_front() {
    let mut chip = chip();
    sprite(&mut chip, 0, 17, 17, 2, 2, 0);
    sprite(&mut chip, 1, 17, 17, 2, 4, 0);
    sprite(&mut chip, 2, 17, 17, 1, 6, 0);
    // The offsets count from the center's far side: 1 here.
    let at = |chip: &I4100| draw(chip).pens[18 * W + 18];
    // Order 1 is in front of order 2. A sprite's tiles are counted in 32 bytes.
    assert_eq!(at(&chip), 6);
    chip.write(0x7_4010, 31 << 11, 0xFFFF);
    // Of one order the list's last is in front, and its first with bit 15 of the priorities.
    assert_eq!(at(&chip), 4);
    chip.sprite_priority = 0x8000;
    assert_eq!(at(&chip), 2);
}

#[test]
fn a_sprite_behind_a_layer_still_hides_the_later_sprites() {
    let mut chip = chip();
    sprite(&mut chip, 0, 17, 17, 5, 4, 0);
    sprite(&mut chip, 1, 17, 17, 1, 2, 0);
    chip.vram[2 * 256 + 2] = 0x8001;
    // Both in front, then the sprites behind layer 0 (front is priority 0).
    let at = |chip: &I4100| draw(chip).pens[18 * W + 18];
    assert_eq!(at(&chip), 2);
    chip.sprite_priority = 0x0500;
    assert_eq!(at(&chip), 1);
    // Orders above 1 have their own priority: the one in front of the layer is still hidden.
    chip.sprite_priority = 0x0101;
    assert_eq!(at(&chip), 1);
}

#[test]
fn a_sprite_s_zoom_follows_the_curve() {
    let wide = |zoom: u16| {
        let mut chip = chip();
        sprite(&mut chip, 0, 33, 33, 0, 2, 0);
        chip.write(0x7_4002, zoom << 10 | 33, 0xFFFF);
        let pens = draw(&chip).pens;
        pens[34 * W..35 * W].iter().filter(|&&p| p == 2).count()
    };
    assert_eq!([0x3F, 0x37, 0x1D, 0x0D, 0x05].map(wide), [2, 4, 8, 16, 32]);
}

#[test]
fn lines_drawn_apart_make_the_same_picture() {
    let mut chip = chip();
    for (i, w) in chip.vram.iter_mut().enumerate() {
        *w = (i as u16).wrapping_mul(0x9E37) & 0xEFFF;
    }
    chip.screen = 0x40;
    for n in 0..60u16 {
        sprite(&mut chip, u32::from(n), n * 5, n * 3, n & 7, n * 8, n & 14);
        chip.write(0x7_4004 + u32::from(n) * 8, 0x2900 | n << 4 & 0xE0 | n << 13, 0xFFFF);
    }
    for flip in [0, 1] {
        chip.screen = 0x40 | flip;
        let whole = draw(&chip);
        let mut lines = Picture::new(W, H, [392, 263]);
        for (from, to) in [(0, 1), (1, 2), (2, 50), (50, 51), (51, H)] {
            lines.clear(&chip, from, to);
            lines.draw(&chip, from, to);
        }
        assert!(whole.pens == lines.pens);
    }
}

#[test]
fn a_write_that_shows_nothing_leaves_the_picture() {
    let mut chip = chip();
    chip.write(0x7_2000, 0x1234, 0xFFFF);
    assert!(!chip.shows(0x7_2000, 0x1234, 0xFFFF));
    assert!(!chip.shows(0x7_2000, 0xFF34, 0x00FF));
    assert!(chip.shows(0x7_2000, 0x1235, 0xFFFF));
    // The scratch RAM, the interrupt registers and the blitter's, but for the one that starts it.
    assert!(!chip.shows(0x7_0000, 1, 0xFFFF));
    assert!(!chip.shows(0x7_88A2, 1, 0xFFFF));
    assert!(!chip.shows(0x7_884A, 1, 0xFFFF));
    assert!(chip.shows(0x7_884C, 1, 0xFFFF));
    assert!(chip.shows(0x7_8870, 1, 0xFFFF));
}

#[test]
fn interrupt_sources_wait_for_their_mask_and_acknowledge() {
    let mut chip = chip();
    chip.vblank();
    assert!(!chip.irq());
    chip.write(0x7_88A4, 0xFE, 0xFFFF);
    assert!(chip.irq());
    chip.write(0x7_88A2, 1, 0xFFFF);
    assert!(!chip.irq());
    // Sources 5 to 7 are lines from outside.
    chip.requested = 0xE0;
    chip.write(0x7_88A2, 0xFF, 0xFFFF);
    assert_eq!(chip.requested, 0xE0);
}

#[test]
fn the_i4300_gives_the_highest_level_and_its_vector() {
    let mut chip = I4100::new(config(Model::I4300), vec![0; 64].into());
    chip.write(0x7_8812, 2, 0xFFFF);
    chip.write(0x7_8814, 5, 0xFFFF);
    chip.write(0x7_882A, 0x47, 0xFFFF);
    chip.write(0x7_8830, 0, 0xFFFF);
    chip.requested = 0b110;
    assert_eq!((chip.irq_level(), chip.irq_vector(5)), (5, 0x47));
    chip.write(0x7_8832, 0b100, 0xFFFF);
    assert_eq!(chip.irq_level(), 2);
}

#[test]
fn a_chip_s_state_comes_back_with_its_colors() {
    let mut chip = chip();
    chip.write(0x7_2002, 0xFFFE, 0xFFFF);
    chip.write(0x7_8870, 77, 0xFFFF);
    let mut io = StateIo::save();
    chip.state(&mut io);
    let mut other = self::chip();
    let mut io = StateIo::load(io.into_bytes());
    other.state(&mut io);
    assert_eq!(io.failed(), None);
    assert_eq!((other.colors[1], other.scroll[0]), ([0xFF; 4], 77));
    let mut io = StateIo::probe();
    chip.state(&mut io);
    assert_eq!(io.shape_hash(), 3_561_056_020_664_064_964, "the layout of `I410` version 1");
}

#[test]
fn a_line_of_the_053936_steps_as_its_registers_say() {
    let mut chip = K053936::new(0, 0);
    assert_eq!(chip.line(0, 0), chip.line(0, 0));
    chip.ctrl[4] = 0x0800;
    let [x0, y0, dx, dy] = chip.line(0, 10);
    let [x1, y1, ..] = chip.line(1, 10);
    assert_eq!((x1 - x0, y1 - y0), (dx, dy));
}

#[test]
fn every_set_has_a_board_and_a_name_of_its_own() {
    let mut seen = HashSet::new();
    for desc in rom_sets() {
        assert!(seen.insert(desc.shortname), "{} twice", desc.shortname);
        assert!(drivers().iter().any(|d| d.driver_id == desc.driver_id), "{}", desc.shortname);
        if desc.driver_id == "metro" {
            assert!(games::game(desc).is_some(), "{} has no board", desc.shortname);
        }
        if let Some(parent) = desc.parent {
            assert!(rom_sets().iter().any(|d| d.shortname == parent), "{parent} is missing");
        }
    }
}

/// `name`'s set with a 68000 program at `400` and nothing but zeros elsewhere.
fn set(name: &str, program: &[u16]) -> LoadedRomSet {
    let desc: &'static RomSetDesc =
        rom_sets().into_iter().find(|d| d.shortname == name).expect("a set of this crate");
    let mut image = vec![0u8; 0x1000];
    image[..8].copy_from_slice(&[0, 0, 0, 0, 0, 0, 4, 0]);
    for v in 2..64 {
        image[v * 4 + 2] = 3;
    }
    // At 0300, where every vector goes: RTE.
    image[0x300..0x302].copy_from_slice(&[0x4E, 0x73]);
    for (to, w) in image[0x400..].as_chunks_mut::<2>().0.iter_mut().zip(program) {
        *to = w.to_be_bytes();
    }
    let mut files: Vec<(&str, Vec<u8>)> = Vec::new();
    for region in desc.regions {
        for e in region.entries {
            let mut data = vec![0; e.size];
            if region.name == "maincpu" {
                let lane = e.offset & 1;
                let wide = region.entries.len() == 1;
                for (i, to) in data.iter_mut().enumerate() {
                    let at = if wide { e.offset + i } else { i * 2 + lane + (e.offset & !1) };
                    *to = image.get(at).copied().unwrap_or(0);
                }
            }
            files.push((e.name, data));
        }
    }
    let files: Vec<(&str, &[u8])> = files.iter().map(|(n, d)| (*n, &d[..])).collect();
    load_rom_set(desc, &build_stored_zip(&files), &EmptyRomSource)
        .unwrap_or_else(|e| panic!("{name}: {e}"))
}

fn board(name: &str) -> Box<dyn ArcadeDriver> {
    // ADDQ.W #1,D0; BRA back
    let set = set(name, &[0x5240, 0x60FC]);
    let id = set.desc.driver_id;
    let factory = drivers().iter().find(|d| d.driver_id == id).expect("its driver");
    (factory.create)(&set, &DriverConfig::default()).unwrap_or_else(|e| panic!("{name}: {e}"))
}

/// One set for each kind of sound and video hardware.
const BOARDS: [&str; 7] =
    ["karatour", "daitorid", "balcube", "vmetal", "mouja", "gstrik2", "hyprduel"];

#[test]
fn a_loaded_board_goes_on_as_the_saved_one() {
    for name in BOARDS.into_iter().chain(["magerror", "blzntrnd"]) {
        let (mut a, mut b) = (board(name), board(name));
        let mut input = FrameInput::default();
        for n in 0..4 {
            input.pads[0] = if n == 2 { ArcadePad(ArcadePad::COIN) } else { ArcadePad::default() };
            a.step_frame(&input, true, true);
        }
        let mut io = StateIo::save();
        a.state(&mut io);
        let bytes = io.into_bytes();
        let mut io = StateIo::load(bytes.clone());
        b.state(&mut io);
        assert_eq!(io.failed(), None, "{name}");
        for _ in 0..3 {
            a.step_frame(&input, true, true);
            b.step_frame(&input, true, true);
            assert!(a.video_frame().rgba == b.video_frame().rgba, "{name}");
            assert!(a.audio_samples() == b.audio_samples(), "{name}");
        }
        let state = |d: &mut dyn ArcadeDriver| {
            let mut io = StateIo::save();
            d.state(&mut io);
            io.into_bytes()
        };
        assert!(state(&mut *a) == state(&mut *b), "{name}");
        let mut io = StateIo::load(bytes[..bytes.len() / 2].to_vec());
        b.state(&mut io);
        assert!(io.failed().is_some(), "{name}");
    }
}

#[test]
fn each_board_s_savestate_layout_is_version_1() {
    let shapes = BOARDS.map(|name| {
        let mut io = StateIo::probe();
        board(name).state(&mut io);
        io.shape_hash()
    });
    let version_1 = [
        7_198_746_119_850_526_955,
        17_319_477_389_845_339_501,
        // Balcube's, whose YMF278B has version 2 of the OPL's section.
        208_657_497_180_746_368,
        573_297_063_309_341_716,
        5_444_297_838_424_493_062,
        4_346_380_768_099_297_916,
        18_394_309_192_429_104_949,
    ];
    assert_eq!(shapes, version_1, "{BOARDS:?}");
}

#[test]
fn a_held_coin_button_drops_one_coin() {
    use super::games::Io;
    use super::inputs::Inputs;
    let mut inputs = Inputs::of(Io::Hyprduel, [0xFFFF; 2], &DriverConfig::default());
    let mut input = FrameInput::default();
    input.pads[0] = ArcadePad(ArcadePad::COIN);
    let mut seen = Vec::new();
    for _ in 0..5 {
        inputs.latch(&input);
        seen.push(inputs.ports.coins & 1);
    }
    assert_eq!(seen, [0, 0, 1, 1, 1]);
}
