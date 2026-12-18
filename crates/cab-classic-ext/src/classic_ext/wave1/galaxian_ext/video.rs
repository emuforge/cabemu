//! Extended Galaxian, Scramble, and Super Cobra video hardware renderer.
//!
//! Ported from audited MAME `mame0289` BSD-3-Clause `galaxian/galaxian_v.cpp`
//! (copyright-holders: Aaron Giles, Couriersud, Robbbert).

use cab_sched::Framebuffer;

use crate::golden::galaxian::{GalaxianStarTable, STAR_RNG_PERIOD};

/// Tile and sprite banking / attribute extension mode (from MAME `galaxian_v.cpp`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExtendMode {
    /// Standard Galaxian / Scramble / Super Cobra / Turtles / Amidar.
    None,
    /// Moon Cresta (`mooncrst_extend_tile_info` / `mooncrst_extend_sprite_info`).
    Mooncrst,
    /// Moon Quasar (`moonqsr_extend_tile_info` / `moonqsr_extend_sprite_info`).
    Moonqsr,
    /// Pisces / UniWar S / Porter / Sky Base (`gfxbank[0]` selects upper 256 tiles / 64 sprites).
    Pisces,
    /// Batman Part 2 / Lady Bug (Galaxian) / Scorpion (`code & 0x80` banked, sprites `+0x40`).
    Batman2,
    /// Jump Bug (`gfxbank[0,1,2,4]` banking).
    Jumpbug,
    /// Moon Shuttle (`attrib & 0x30` bits select 4 banks of tiles/sprites).
    Mshuttle,
    /// Mighty Monkey (`gfxbank[0]` and `gfxbank[2]` select 4 banks).
    Mimonkey,
    /// Bagman MC / Ghostmuncher / GM Galaxian (`gfxbank[0]` shifts code and color bank).
    Bagmanmc,
    /// Calipso (8-bit sprite codes without H/V flip).
    Calipso,
    /// Frogger on Galaxian PCB (rotated 3-bit color attributes).
    Frogger,
    /// Kong / Time Fighter / Fantastic (tiles standard, sprites `+0x40`).
    UpperSprites,
    /// Nihon SFX / Monster Zero (tiles `+0x100`, sprites standard, `sfx_adjust`).
    Sfx,
    /// Crazy Kong on Scramble PCB (sprites use `mshuttle_extend_sprite_info`).
    Ckongs,
    /// Namennayo (extra attribute RAM + 2nd color PROM bank for sprites).
    Namenayo,
    /// Guttang Gottong (`code |= 0x40` for sprites).
    Guttangt,
    /// Hoei Space Battle (`gfxbank[0..5]`).
    Sbhoei,
    /// Jetsoft BMX Stunts (`base[2] & 0x10` selects upper sprites).
    Bmxstunts,
    /// Harem (`racknrol_tbank` per 4 columns, `gfxbank[0]` for sprites).
    Harem,
    /// A.D. 2083 (`drivfrcg_get_tile_info` + `ad2083_modify_spritecode`).
    Ad2083,
}

/// Background fill and starfield rendering mode.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BackgroundMode {
    /// Solid black background with no stars.
    Black,
    /// Black background + scrolling 17-bit LFSR Galaxian starfield.
    GalaxianStars,
    /// Switchable dark blue background (`0x000056`) + blinking Scramble starfield.
    ScrambleBlueStars,
    /// Horizontally split blue background (x < 56) + blinking Scramble starfield (Anteater).
    AnteaterSplitStars,
    /// Switchable dark blue background + Galaxian starfield clipped to x < 232 (Jump Bug).
    JumpbugBlueStars,
    /// Programmable 3-bit RGB background (`R=0x55, G=0x47, B=0x55`) with no stars (Turtles/Amidar).
    TurtlesRgb,
    /// Strategy X: the 3-bit RGB latches (`R=0x7C, G=0x3C, B=0x47`) gated per 8-pixel column by the
    /// `user1` PROM (bit 1 low passes red and green, bit 0 low passes blue).
    StratgyxProm,
    /// Programmable 3-bit RGB background + blinking Scramble starfield (SFX).
    SfxRgbStars,
    /// Frogger horizontal river color split (`0x000047`, x < 128).
    FroggerRiver,
    /// Stern Minefield graduated blue sky (x < 128) + brown ground (128 <= x < 248) + top-half stars.
    MinefldGradient,
    /// Stern Rescue graduated blue sky (x < 128) + blue sea (128 <= x < 248) + top-half stars.
    RescueGradient,
    /// Mariner graduated blue ocean background driven by 32-byte PROM `user2` + stars.
    MarinerOcean,
}

/// Bullet rendering mode.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExtBulletMode {
    /// No bullets rendered.
    None,
    /// Galaxian: 4-pixel-wide shells (white) and missile (yellow).
    Galaxian,
    /// Scramble / Super Cobra: 2-pixel-wide yellow shells.
    Scramble,
    /// Stern Rescue / Minefield: 2x2-pixel yellow bullets at `x - 6`.
    Rescue,
    /// The End: 4-pixel-wide shells/missile with green and blue swapped.
    TheEnd,
    /// Moon Shuttle: 4-pixel-wide color-cycled / purple bullets.
    Mshuttle,
    /// Nihon SFX: Scramble bullets shifted +16 pixels horizontally.
    Sfx,
    /// Dark Planet: 2-pixel-wide bullets colored by `darkplnt_bullet_color` (red or cyan).
    Darkplnt,
}

/// Decodes a 32-byte or 64-byte Galaxold/Scobra resistor-weighted color PROM (`0x21/0x47/0x97` R/G,
/// `0x52/0xAD` B, matching MAME `galaxold_palette`).
#[must_use]
pub fn decode_galaxold_palette(prom: &[u8]) -> [[u8; 4]; 64] {
    let mut out = [[0, 0, 0, 0xFF]; 64];
    let len = prom.len().max(1);
    for (i, slot) in out.iter_mut().enumerate() {
        let byte = prom.get(i % len).copied().unwrap_or(0);
        let r = 0x21 * (byte & 1) + 0x47 * ((byte >> 1) & 1) + 0x97 * ((byte >> 2) & 1);
        let g = 0x21 * ((byte >> 3) & 1) + 0x47 * ((byte >> 4) & 1) + 0x97 * ((byte >> 5) & 1);
        let b = 0x52 * ((byte >> 6) & 1) + 0xAD * ((byte >> 7) & 1);
        *slot = [r, g, b, 0xFF];
    }
    out
}

/// Decodes Dark Planet's red/blue-only 32-byte color PROM (`galaxold_v.cpp` `darkplnt_palette`:
/// bits 0..2 = R, G = 0, bits 3..5 = B).
#[must_use]
pub fn decode_darkplnt_palette(prom: &[u8]) -> [[u8; 4]; 64] {
    let mut out = [[0, 0, 0, 0xFF]; 64];
    let len = prom.len().max(1);
    for (i, slot) in out.iter_mut().enumerate() {
        let byte = prom.get(i % len).copied().unwrap_or(0);
        let r = 0x21 * (byte & 1) + 0x47 * ((byte >> 1) & 1) + 0x97 * ((byte >> 2) & 1);
        let b = 0x21 * ((byte >> 3) & 1) + 0x47 * ((byte >> 4) & 1) + 0x97 * ((byte >> 5) & 1);
        *slot = [r, 0, b, 0xFF];
    }
    out
}

/// Decodes a 32-byte or 64-byte Galaxian-family resistor-weighted color PROM (`1000/470/220` ohm
/// with 470 ohm pulldown, matching MAME `galaxian_palette`).
#[must_use]
pub fn decode_extended_palette(prom: &[u8]) -> [[u8; 4]; 64] {
    const W3: [u32; 3] = [29, 62, 133];
    const W2: [u32; 2] = [71, 153];
    let mut out = [[0, 0, 0, 0xFF]; 64];
    let len = prom.len().max(1);
    for (i, slot) in out.iter_mut().enumerate() {
        let byte = prom.get(i % len).copied().unwrap_or(0);
        let r = (u32::from(byte & 1) * W3[0]
            + u32::from((byte >> 1) & 1) * W3[1]
            + u32::from((byte >> 2) & 1) * W3[2])
            .min(255) as u8;
        let g = (u32::from((byte >> 3) & 1) * W3[0]
            + u32::from((byte >> 4) & 1) * W3[1]
            + u32::from((byte >> 5) & 1) * W3[2])
            .min(255) as u8;
        let b = (u32::from((byte >> 6) & 1) * W2[0] + u32::from((byte >> 7) & 1) * W2[1]).min(255)
            as u8;
        *slot = [r, g, b, 0xFF];
    }
    out
}

/// Video state inputs passed to [`render_extended_galaxian_frame`].
pub(crate) struct VideoRenderParams<'a> {
    /// `1 KB` tilemap VRAM (`32 x 32`).
    pub vram: &'a [u8; 0x0400],
    /// `256 B` object RAM (`0x00..0x3F` scroll/color, `0x40..0x5F` sprites, `0x60..0x7F` bullets).
    pub objram: &'a [u8; 0x0100],
    /// Decoded 8x8 2-bit planar tiles.
    pub tiles: &'a [[u8; 64]],
    /// Decoded 16x16 2-bit planar sprites.
    pub sprites: &'a [[u8; 256]],
    /// Decoded 64-entry RGBA color palette (indices `0..32` standard, `32..64` optional 2nd PROM).
    pub palette: &'a [[u8; 4]; 64],
    /// Precomputed 17-bit LFSR starfield table.
    pub stars: &'a GalaxianStarTable,
    /// Tile/sprite extension mode.
    pub extend: ExtendMode,
    /// Background fill and starfield mode.
    pub bg_mode: BackgroundMode,
    /// Bullet rendering mode.
    pub bullet_mode: ExtBulletMode,
    /// 5 graphics bank latches (`m_gfxbank[0..5]`).
    pub gfxbank: [u8; 5],
    /// Horizontal screen flip.
    pub flip_x: bool,
    /// Vertical screen flip.
    pub flip_y: bool,
    /// Starfield enabled flag.
    pub stars_enabled: bool,
    /// Starfield LFSR frame origin.
    pub star_origin: u32,
    /// Scramble starfield blink counter (`0..3`).
    pub star_blink: u8,
    /// Scramble/Jumpbug blue background enable.
    pub bg_enable: bool,
    /// Turtles/SFX/Strategy X RGB background latches.
    pub bg_rgb: [bool; 3],
    /// Dark Planet bullet color latch.
    pub darkplnt_bullet_color: bool,
    /// Namennayo extra attribute RAM (`32` bytes).
    pub exattrram: &'a [u8; 32],
    /// Harem per-4-column tile bank byte.
    pub harem_tbank: u8,
    /// Frogger nibble-swap coordinate adjustment.
    pub frogger_adjust: bool,
    /// Nihon SFX coordinate adjustment.
    pub sfx_adjust: bool,
    /// Three bit planes, eight pens a colour (New Sinbad 7).
    pub pens8: bool,
    /// Optional 32-byte background PROM (`user1`): Mariner's ocean gradient, Strategy X's column gates.
    pub bg_prom: &'a [u8],
    /// Optional extra sprite pages (`0x9900..=0x9BFF`, 3 x 256 B) for `timefgtr`.
    pub extra_objram: &'a [u8],
}

#[inline]
fn draw_star_row(
    pixels: &mut [u8],
    stars: &GalaxianStarTable,
    y: usize,
    maxx: usize,
    mut star_offs: u32,
    starmask: u8,
) {
    star_offs %= STAR_RNG_PERIOD;
    let v_line = y + 16;
    for x in 0..maxx.min(256) {
        let enable_star = ((v_line ^ (x >> 3)) & 1) != 0;
        let s0 = stars.entries[star_offs as usize];
        star_offs += 1;
        if star_offs >= STAR_RNG_PERIOD {
            star_offs = 0;
        }
        let s1 = stars.entries[star_offs as usize];
        star_offs += 1;
        if star_offs >= STAR_RNG_PERIOD {
            star_offs = 0;
        }
        let chosen = if (s0 & 0x80) != 0 && (s0 & starmask) != 0 {
            Some(s0 & 0x3F)
        } else if (s1 & 0x80) != 0 && (s1 & starmask) != 0 {
            Some(s1 & 0x3F)
        } else {
            None
        };
        if enable_star && let Some(ci) = chosen {
            let off = (y * 256 + x) * 4;
            pixels[off..off + 4].copy_from_slice(&stars.colors[usize::from(ci)]);
        }
    }
}

#[inline]
fn put_pixel(pixels: &mut [u8], x: i32, y: usize, color: [u8; 4]) {
    if (0..256).contains(&x) && y < 224 {
        let off = (y * 256 + x as usize) * 4;
        pixels[off..off + 4].copy_from_slice(&color);
    }
}

/// Renders one `256 x 224` frame of Galaxian-derived video hardware into `fb`.
pub(crate) fn render_extended_galaxian_frame(fb: &mut Framebuffer, p: &VideoRenderParams<'_>) {
    let pixels = fb.rgba_mut();

    // 1. Background fill and starfield
    match p.bg_mode {
        BackgroundMode::Black => {
            for px in pixels.as_chunks_mut::<4>().0 {
                *px = [0, 0, 0, 0xFF];
            }
        }
        BackgroundMode::GalaxianStars => {
            for px in pixels.as_chunks_mut::<4>().0 {
                *px = [0, 0, 0, 0xFF];
            }
            if p.stars_enabled {
                for y in 0..224usize {
                    let so = (p.star_origin + ((y + 16) as u32) * 512) % STAR_RNG_PERIOD;
                    draw_star_row(pixels, p.stars, y, 256, so, 0xFF);
                }
            }
        }
        BackgroundMode::ScrambleBlueStars => {
            let bg = if p.bg_enable { [0x00, 0x00, 0x56, 0xFF] } else { [0, 0, 0, 0xFF] };
            for px in pixels.as_chunks_mut::<4>().0 {
                *px = bg;
            }
            if p.stars_enabled {
                const MASKS: [u8; 4] = [0x20, 0x08, 0xFF, 0xFF];
                let bs = (p.star_blink & 3) as usize;
                for y in 0..224usize {
                    if bs != 2 || ((y + 16) & 2) != 0 {
                        let so = (((y + 16) as u32) * 512) % STAR_RNG_PERIOD;
                        draw_star_row(pixels, p.stars, y, 256, so, MASKS[bs]);
                    }
                }
            }
        }
        BackgroundMode::AnteaterSplitStars => {
            let blue = if p.bg_enable { [0x00, 0x00, 0x56, 0xFF] } else { [0, 0, 0, 0xFF] };
            let black = [0, 0, 0, 0xFF];
            for y in 0..224usize {
                for x in 0..256usize {
                    let is_blue = if p.flip_x { x >= 200 } else { x < 56 };
                    let off = (y * 256 + x) * 4;
                    pixels[off..off + 4].copy_from_slice(if is_blue { &blue } else { &black });
                }
            }
            if p.stars_enabled {
                const MASKS: [u8; 4] = [0x20, 0x08, 0xFF, 0xFF];
                let bs = (p.star_blink & 3) as usize;
                for y in 0..224usize {
                    if bs != 2 || ((y + 16) & 2) != 0 {
                        let so = (((y + 16) as u32) * 512) % STAR_RNG_PERIOD;
                        draw_star_row(pixels, p.stars, y, 256, so, MASKS[bs]);
                    }
                }
            }
        }
        BackgroundMode::JumpbugBlueStars => {
            let bg = if p.bg_enable { [0x00, 0x00, 0x56, 0xFF] } else { [0, 0, 0, 0xFF] };
            for px in pixels.as_chunks_mut::<4>().0 {
                *px = bg;
            }
            if p.stars_enabled {
                for y in 0..224usize {
                    let so = (p.star_origin + ((y + 16) as u32) * 512) % STAR_RNG_PERIOD;
                    draw_star_row(pixels, p.stars, y, 232, so, 0xFF);
                }
            }
        }
        BackgroundMode::TurtlesRgb => {
            let bg = [
                if p.bg_rgb[0] { 0x55 } else { 0x00 },
                if p.bg_rgb[1] { 0x47 } else { 0x00 },
                if p.bg_rgb[2] { 0x55 } else { 0x00 },
                0xFF,
            ];
            for px in pixels.as_chunks_mut::<4>().0 {
                *px = bg;
            }
        }
        BackgroundMode::StratgyxProm => {
            // Background generator resistors 270/560/470 ohm (`galaxold_v.cpp` stratgyx_palette,
            // stratgyx_draw_background).
            let mut row = [[0u8, 0, 0, 0xFF]; 256];
            for (col, span) in row.as_chunks_mut::<8>().0.iter_mut().enumerate() {
                let gate = p.bg_prom.get(col).copied().unwrap_or(0xFF);
                let rg = (gate & 0x02) == 0;
                let c = [
                    if rg && p.bg_rgb[0] { 0x7C } else { 0x00 },
                    if rg && p.bg_rgb[1] { 0x3C } else { 0x00 },
                    if (gate & 0x01) == 0 && p.bg_rgb[2] { 0x47 } else { 0x00 },
                    0xFF,
                ];
                span.fill(c);
            }
            if p.flip_x {
                row.reverse();
            }
            for line in pixels.as_chunks_mut::<{ 256 * 4 }>().0 {
                line.as_chunks_mut::<4>().0.copy_from_slice(&row);
            }
        }
        BackgroundMode::SfxRgbStars => {
            let bg = [
                if p.bg_rgb[0] { 0x55 } else { 0x00 },
                if p.bg_rgb[1] { 0x47 } else { 0x00 },
                if p.bg_rgb[2] { 0x55 } else { 0x00 },
                0xFF,
            ];
            for px in pixels.as_chunks_mut::<4>().0 {
                *px = bg;
            }
            if p.stars_enabled {
                const MASKS: [u8; 4] = [0x20, 0x08, 0xFF, 0xFF];
                let bs = (p.star_blink & 3) as usize;
                for y in 0..224usize {
                    if bs != 2 || ((y + 16) & 2) != 0 {
                        let so = (((y + 16) as u32) * 512) % STAR_RNG_PERIOD;
                        draw_star_row(pixels, p.stars, y, 256, so, MASKS[bs]);
                    }
                }
            }
        }
        BackgroundMode::FroggerRiver => {
            let river = [0x00, 0x00, 0x47, 0xFF];
            let black = [0, 0, 0, 0xFF];
            for y in 0..224usize {
                for x in 0..256usize {
                    let is_river = if p.flip_x { x >= 128 } else { x < 128 };
                    let off = (y * 256 + x) * 4;
                    pixels[off..off + 4].copy_from_slice(if is_river { &river } else { &black });
                }
            }
        }
        BackgroundMode::MinefldGradient | BackgroundMode::RescueGradient => {
            let is_minefld = p.bg_mode == BackgroundMode::MinefldGradient;
            if p.bg_enable {
                let mut row_colors = [[0u8, 0, 0, 0xFF]; 256];
                for (x, slot) in row_colors.iter_mut().enumerate().take(128) {
                    *slot = [0, x as u8, (x * 2) as u8, 0xFF];
                }
                for i in 0..120usize {
                    row_colors[128 + i] = if is_minefld {
                        [((i * 3) / 2) as u8, ((i * 3) / 4) as u8, (i / 2) as u8, 0xFF]
                    } else {
                        let idx = i + 8;
                        [0, idx as u8, (idx * 2) as u8, 0xFF]
                    };
                }
                for y in 0..224usize {
                    let row_off = y * 256 * 4;
                    for (x, c) in row_colors.iter().enumerate() {
                        let off = row_off + x * 4;
                        pixels[off..off + 4].copy_from_slice(c);
                    }
                }
            } else {
                for px in pixels.as_chunks_mut::<4>().0 {
                    *px = [0, 0, 0, 0xFF];
                }
            }
            if p.stars_enabled {
                const MASKS: [u8; 4] = [0x20, 0x08, 0xFF, 0xFF];
                let bs = (p.star_blink & 3) as usize;
                for y in 0..224usize {
                    if bs != 2 || ((y + 16) & 2) != 0 {
                        let so = (((y + 16) as u32) * 512) % STAR_RNG_PERIOD;
                        draw_star_row(pixels, p.stars, y, 128, so, MASKS[bs]);
                    }
                }
            }
        }
        BackgroundMode::MarinerOcean => {
            // Mariner ocean gradient PROM (`user1`, indexed by 8-pixel column `eff_x >> 3`,
            // 4-bit blue weights 14/31/67/143).
            let mut row_colors = [[0u8, 0, 0, 0xFF]; 256];
            for (x, slot) in row_colors.iter_mut().enumerate() {
                let eff_x = if p.flip_x { 255 - x } else { x };
                let v = p.bg_prom.get(((eff_x >> 3) + 1) & 0x1F).copied().unwrap_or(0);
                let b =
                    14 * (v & 1) + 31 * ((v >> 1) & 1) + 67 * ((v >> 2) & 1) + 143 * ((v >> 3) & 1);
                *slot = [0, 0, b, 0xFF];
            }
            for y in 0..224usize {
                let row_off = y * 256 * 4;
                for (x, c) in row_colors.iter().enumerate() {
                    let off = row_off + x * 4;
                    pixels[off..off + 4].copy_from_slice(c);
                }
            }
            if p.stars_enabled {
                for y in 0..224usize {
                    let so = (p.star_origin + ((y + 16) as u32) * 512) % STAR_RNG_PERIOD;
                    draw_star_row(pixels, p.stars, y, 256, so, 0xFF);
                    // Mariner masks stars out of the black score area (eff_x < 64).
                    let row_off = y * 256 * 4;
                    let (start, end) = if p.flip_x { (192, 256) } else { (0, 64) };
                    for (x, c) in row_colors.iter().enumerate().take(end).skip(start) {
                        let off = row_off + x * 4;
                        pixels[off..off + 4].copy_from_slice(c);
                    }
                }
            }
        }
    }

    // 2. Column-scrolled 32x32 tilemap
    let tile_count = p.tiles.len().max(1);
    // Harem draws pen 0 too: its sky, river and sand are the tiles' own colours
    // (`galaxold_v.cpp` video_start harem, opaque tilemap).
    let opaque_tiles = p.extend == ExtendMode::Harem;
    for sy in 0..224usize {
        let eff_y = if p.flip_y { 239 - sy } else { sy + 16 };
        for sx in 0..256usize {
            let eff_x = if p.flip_x { 255 - sx } else { sx };
            // Galaxian's tilemap is in rows with each column scrolled; Nihon's SF-X board turns it
            // to columns with each row scrolled (`galaxian_v.cpp` video_start, sfx_adjust).
            let (row, col, attrib, tile_y, tile_x) = if p.sfx_adjust {
                let row = (eff_y >> 3) & 0x1F;
                let tile_x = (eff_x + usize::from(p.objram[row * 2])) & 0xFF;
                (row, tile_x >> 3, p.objram[row * 2 + 1], eff_y, tile_x)
            } else {
                let col = eff_x >> 3;
                let raw_scroll = p.objram[col * 2];
                let scroll = if p.frogger_adjust { raw_scroll.rotate_left(4) } else { raw_scroll };
                let tile_y = (eff_y + usize::from(scroll)) & 0xFF;
                (tile_y >> 3, col, p.objram[col * 2 + 1], tile_y, eff_x)
            };

            let mut code = u16::from(if p.sfx_adjust {
                p.vram[col * 32 + row]
            } else {
                p.vram[row * 32 + col]
            });
            let mut color = attrib & 0x07;

            match p.extend {
                ExtendMode::None
                | ExtendMode::Calipso
                | ExtendMode::UpperSprites
                | ExtendMode::Ckongs
                | ExtendMode::Guttangt
                | ExtendMode::Bmxstunts => {}
                ExtendMode::Mooncrst => {
                    if (p.gfxbank[2] & 1) != 0 && (code & 0xC0) == 0x80 {
                        code = (code & 0x3F)
                            | (u16::from(p.gfxbank[0] & 1) << 6)
                            | (u16::from(p.gfxbank[1] & 1) << 7)
                            | 0x0100;
                    }
                }
                ExtendMode::Moonqsr => {
                    code |= u16::from(attrib & 0x20) << 3;
                }
                ExtendMode::Pisces => {
                    // The whole latched byte extends the code (`galaxian_v.cpp` galaxian_gfxbank_w).
                    code |= u16::from(p.gfxbank[0]) << 8;
                }
                ExtendMode::Batman2 => {
                    if (code & 0x80) != 0 {
                        code |= u16::from(p.gfxbank[0] & 1) << 8;
                    }
                }
                ExtendMode::Jumpbug => {
                    if (code & 0xC0) == 0x80 && (p.gfxbank[2] & 1) != 0 {
                        code = code.wrapping_add(
                            128 + (u16::from(p.gfxbank[0] & 1) << 6)
                                + (u16::from(p.gfxbank[1] & 1) << 7)
                                + (u16::from(!p.gfxbank[4] & 1) << 8),
                        );
                    }
                }
                ExtendMode::Mshuttle | ExtendMode::Ad2083 => {
                    code |= u16::from(attrib & 0x30) << 4;
                }
                ExtendMode::Mimonkey => {
                    code |= (u16::from(p.gfxbank[0] & 1) << 8) | (u16::from(p.gfxbank[2] & 1) << 9);
                }
                ExtendMode::Bagmanmc => {
                    code |= u16::from(p.gfxbank[0] & 1) << 9;
                    color |= (p.gfxbank[0] & 1) << 3;
                }
                ExtendMode::Frogger => {
                    color = ((color >> 1) & 0x03) | ((color << 2) & 0x04);
                }
                ExtendMode::Sfx => {
                    code = code.wrapping_add(0x0100);
                }
                ExtendMode::Namenayo => {
                    if (attrib & 0x01) == 0 {
                        let attr = p.exattrram[row & 0x1F];
                        code = code.wrapping_add(u16::from((attr & 0x38) >> 3) * 0x0100);
                        color = attr & 0x07;
                    } else if (attrib & 0xFE) == 0x20 {
                        code = code.wrapping_add(0x0400);
                    }
                }
                ExtendMode::Sbhoei => {
                    if (((p.gfxbank[2] & 1) != 0) && (code & 0xC0) == 0x80)
                        || (((p.gfxbank[3] & 1) != 0) && (code & 0xC0) == 0xC0)
                    {
                        code = (code & 0x3F)
                            | (u16::from(p.gfxbank[0] & 1) << 6)
                            | (u16::from(p.gfxbank[1] & 1) << 7)
                            | (0x0100u16 << (p.gfxbank[4] & 1));
                    }
                }
                ExtendMode::Harem => {
                    let bank_bit = (p.harem_tbank >> (col >> 2)) & 1;
                    code |= u16::from(bank_bit) << 8;
                }
            }

            let pen = p.tiles[usize::from(code) % tile_count][(tile_y & 7) * 8 + (tile_x & 7)];
            if pen != 0 || opaque_tiles {
                let pal_idx = pen_index(p, color, pen);
                let off = (sy * 256 + sx) * 4;
                pixels[off..off + 4].copy_from_slice(&p.palette[pal_idx]);
            }
        }
    }

    // 3. Hardware bullets (8 slots at objram[0x60..0x7F])
    if p.bullet_mode != ExtBulletMode::None {
        const MSHUTTLE_COLORS: [[u8; 4]; 8] = [
            [0xFF, 0xFF, 0xFF, 0xFF],
            [0xFF, 0xFF, 0x00, 0xFF],
            [0x00, 0xFF, 0xFF, 0xFF],
            [0x00, 0xFF, 0x00, 0xFF],
            [0xFF, 0x00, 0xFF, 0xFF],
            [0xFF, 0x00, 0x00, 0xFF],
            [0x00, 0x00, 0xFF, 0xFF],
            [0x00, 0x00, 0x00, 0xFF],
        ];
        for sy in 0..224usize {
            let v_line = (sy + 16) as u8;
            let mut shell: Option<usize> = None;
            let mut missile: Option<usize> = None;

            let effy_first3 =
                if p.flip_y { v_line.wrapping_sub(1) ^ 0xFF } else { v_line.wrapping_sub(1) };
            for which in 0..3usize {
                if p.objram[0x60 + which * 4 + 1].wrapping_add(effy_first3) == 0xFF {
                    shell = Some(which);
                }
            }
            let effy_rest = if p.flip_y { v_line ^ 0xFF } else { v_line };
            for which in 3..8usize {
                if p.objram[0x60 + which * 4 + 1].wrapping_add(effy_rest) == 0xFF {
                    if which != 7 {
                        shell = Some(which);
                    } else {
                        missile = Some(which);
                    }
                }
            }

            let draw_one = |pixels: &mut [u8], which: usize| {
                let x = 255i32 - i32::from(p.objram[0x60 + which * 4 + 3]);
                match p.bullet_mode {
                    ExtBulletMode::None => {}
                    ExtBulletMode::Galaxian => {
                        let c = if which == 7 {
                            [0xFF, 0xFF, 0x00, 0xFF]
                        } else {
                            [0xFF, 0xFF, 0xFF, 0xFF]
                        };
                        for dx in 0..4 {
                            put_pixel(pixels, x - 4 + dx, sy, c);
                        }
                    }
                    ExtBulletMode::TheEnd => {
                        // Galaxian with G and B swapped
                        let c = if which == 7 {
                            [0xFF, 0x00, 0xFF, 0xFF]
                        } else {
                            [0xFF, 0xFF, 0xFF, 0xFF]
                        };
                        for dx in 0..4 {
                            put_pixel(pixels, x - 4 + dx, sy, c);
                        }
                    }
                    ExtBulletMode::Scramble => {
                        let c = [0xFF, 0xFF, 0x00, 0xFF];
                        put_pixel(pixels, x - 5, sy, c);
                        put_pixel(pixels, x - 6, sy, c);
                    }
                    ExtBulletMode::Rescue => {
                        let c = [0xEF, 0xEF, 0x00, 0xFF];
                        let bx = if p.flip_x { x - 5 } else { x - 6 };
                        put_pixel(pixels, bx, sy, c);
                        put_pixel(pixels, bx + 1, sy, c);
                        if sy + 1 < 224 {
                            put_pixel(pixels, bx, sy + 1, c);
                            put_pixel(pixels, bx + 1, sy + 1, c);
                        }
                    }
                    ExtBulletMode::Sfx => {
                        let c = [0xFF, 0xFF, 0x00, 0xFF];
                        put_pixel(pixels, x + 11, sy, c);
                        put_pixel(pixels, x + 10, sy, c);
                    }
                    ExtBulletMode::Darkplnt => {
                        let c = if p.darkplnt_bullet_color {
                            [0xEF, 0x00, 0x00, 0xFF]
                        } else {
                            [0x00, 0x00, 0xEF, 0xFF]
                        };
                        put_pixel(pixels, x - 5, sy, c);
                        put_pixel(pixels, x - 6, sy, c);
                    }
                    ExtBulletMode::Mshuttle => {
                        for step in 1..=4 {
                            let bx = x - step;
                            let c = if (bx & 0x40) == 0 {
                                MSHUTTLE_COLORS[((bx >> 2) & 7) as usize]
                            } else {
                                [0xFF, 0x00, 0xFF, 0xFF]
                            };
                            put_pixel(pixels, bx, sy, c);
                        }
                    }
                }
            };

            if let Some(s) = shell {
                draw_one(pixels, s);
            }
            if let Some(m) = missile {
                draw_one(pixels, m);
            }
        }
    }

    // 4. Hardware sprites (8 entries at objram[0x40..0x5F], drawn 7 down to 0;
    //    `timefgtr` adds 3 extra 256-byte pages at 0x9900..0x9BFF).
    let spr_count = p.sprites.len().max(1);
    let clip_min_x: usize = if p.flip_x { 0 } else { 16 };
    let clip_max_x: usize = if p.flip_x { 240 } else { 256 };

    let extra_pages = p.extra_objram.len() / 0x100;
    for page_idx in (0..=extra_pages).rev() {
        let page: &[u8] = if page_idx == 0 {
            p.objram
        } else {
            let off = (page_idx - 1) * 0x100;
            &p.extra_objram[off..off + 0x100]
        };
        for slot in (0..8usize).rev() {
            let base = &page[0x40 + slot * 4..0x40 + slot * 4 + 4];
            if page_idx > 0 && base[0] == 0 && base[3] == 0 {
                continue;
            }
            let mut sy = 240u8.wrapping_sub(base[0].wrapping_sub(u8::from(slot < 3)));
            let mut sx = base[3];
            if p.frogger_adjust {
                sx = sx.rotate_left(4);
            }
            if p.sfx_adjust {
                sx = sx.wrapping_add(16);
            }

            let mut code = u16::from(base[1] & 0x3F);
            let mut flipx = (base[1] & 0x40) != 0;
            let mut flipy = (base[1] & 0x80) != 0;
            let mut color = base[2] & 0x07;

            match p.extend {
                ExtendMode::None | ExtendMode::Sfx => {}
                ExtendMode::Mooncrst => {
                    if (p.gfxbank[2] & 1) != 0 && (code & 0x30) == 0x20 {
                        code = (code & 0x0F)
                            | (u16::from(p.gfxbank[0] & 1) << 4)
                            | (u16::from(p.gfxbank[1] & 1) << 5)
                            | 0x40;
                    }
                }
                ExtendMode::Moonqsr => {
                    code |= u16::from(base[2] & 0x20) << 1;
                }
                ExtendMode::Pisces => {
                    code |= u16::from(p.gfxbank[0]) << 6;
                }
                ExtendMode::Harem => {
                    code |= u16::from(p.gfxbank[0] & 1) << 6;
                }
                ExtendMode::Batman2 | ExtendMode::UpperSprites => {
                    code = code.wrapping_add(0x40);
                }
                ExtendMode::Jumpbug => {
                    if (code & 0x30) == 0x20 && (p.gfxbank[2] & 1) != 0 {
                        code = code.wrapping_add(
                            32 + (u16::from(p.gfxbank[0] & 1) << 4)
                                + (u16::from(p.gfxbank[1] & 1) << 5)
                                + (u16::from(!p.gfxbank[4] & 1) << 6),
                        );
                    }
                }
                ExtendMode::Mshuttle | ExtendMode::Ckongs => {
                    code |= u16::from(base[2] & 0x30) << 2;
                }
                ExtendMode::Mimonkey => {
                    code |= (u16::from(p.gfxbank[0] & 1) << 6) | (u16::from(p.gfxbank[2] & 1) << 7);
                }
                ExtendMode::Bagmanmc => {
                    code |= (u16::from(p.gfxbank[0] & 1) << 7) | 0x40;
                    color |= (p.gfxbank[0] & 1) << 3;
                }
                ExtendMode::Calipso => {
                    code = u16::from(base[1]);
                    flipx = false;
                    flipy = false;
                }
                ExtendMode::Frogger => {
                    color = ((color >> 1) & 0x03) | ((color << 2) & 0x04);
                }
                ExtendMode::Namenayo => {
                    if (base[2] & 0x08) != 0 {
                        code = code.wrapping_add(0x40);
                    }
                    color = color.wrapping_add(8);
                }
                ExtendMode::Guttangt => {
                    code |= 0x40;
                }
                ExtendMode::Sbhoei => {
                    if (((p.gfxbank[2] & 1) != 0) && (code & 0x30) == 0x20)
                        || (((p.gfxbank[3] & 1) != 0) && (code & 0x30) == 0x30)
                    {
                        code = (code & 0x0F)
                            | (u16::from(p.gfxbank[0] & 1) << 4)
                            | (u16::from(p.gfxbank[1] & 1) << 5)
                            | (0x40u16 << (p.gfxbank[4] & 1));
                    }
                }
                ExtendMode::Bmxstunts => {
                    if (base[2] & 0x10) != 0 {
                        code = code.wrapping_add(0x40);
                    }
                }
                ExtendMode::Ad2083 => {
                    code = u16::from(base[1] & 0x7F) | (u16::from(base[2] & 0x30) << 2);
                    flipx = false;
                }
            }

            if p.flip_x {
                sx = 240u8.wrapping_sub(sx);
                flipx = !flipx;
            }
            if p.flip_y {
                sy = 240u8.wrapping_sub(sy);
                flipy = !flipy;
            }

            let spr = &p.sprites[usize::from(code) % spr_count];
            for py in 0..16usize {
                let v_line = usize::from(sy).wrapping_add(py) & 0xFF;
                if !(16..240).contains(&v_line) {
                    continue;
                }
                let out_y = v_line - 16;
                let src_y = if flipy { 15 - py } else { py };
                for px in 0..16usize {
                    let out_x = usize::from(sx).wrapping_add(px) & 0xFF;
                    if out_x < clip_min_x || out_x >= clip_max_x {
                        continue;
                    }
                    let src_x = if flipx { 15 - px } else { px };
                    let pen = spr[src_y * 16 + src_x];
                    if pen != 0 {
                        let pal_idx = pen_index(p, color, pen);
                        let off = (out_y * 256 + out_x) * 4;
                        pixels[off..off + 4].copy_from_slice(&p.palette[pal_idx]);
                    }
                }
            }
        }
    }
}

/// The palette entry of `pen` in `color`: four pens a colour, or eight on three-plane boards,
/// whose 32 entries make four colours (`scramble.cpp` gfx_newsin7).
fn pen_index(p: &VideoRenderParams<'_>, color: u8, pen: u8) -> usize {
    if p.pens8 {
        (usize::from(color & 3) * 8 + usize::from(pen)) & 0x1F
    } else {
        (usize::from(color) * 4 + usize::from(pen)) & 0x3F
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Fixture {
        vram: [u8; 0x400],
        objram: [u8; 0x100],
        tiles: Vec<[u8; 64]>,
        sprites: Vec<[u8; 256]>,
        palette: [[u8; 4]; 64],
        stars: GalaxianStarTable,
        exattrram: [u8; 32],
        bg_prom: Vec<u8>,
    }

    impl Fixture {
        fn new() -> Self {
            let mut palette = [[0, 0, 0, 0xFF]; 64];
            for (i, c) in palette.iter_mut().enumerate() {
                *c = [i as u8, 0x10, 0x20, 0xFF];
            }
            Self {
                vram: [0; 0x400],
                objram: [0; 0x100],
                tiles: vec![[0; 64]; 1024],
                sprites: vec![[0; 256]; 256],
                palette,
                stars: GalaxianStarTable::build(),
                exattrram: [0; 32],
                bg_prom: Vec::new(),
            }
        }

        fn params(&self, extend: ExtendMode, bg_mode: BackgroundMode) -> VideoRenderParams<'_> {
            VideoRenderParams {
                vram: &self.vram,
                objram: &self.objram,
                tiles: &self.tiles,
                sprites: &self.sprites,
                palette: &self.palette,
                stars: &self.stars,
                extend,
                bg_mode,
                bullet_mode: ExtBulletMode::None,
                gfxbank: [0; 5],
                flip_x: false,
                flip_y: false,
                stars_enabled: false,
                star_origin: 0,
                star_blink: 0,
                bg_enable: false,
                bg_rgb: [false; 3],
                darkplnt_bullet_color: false,
                exattrram: &self.exattrram,
                harem_tbank: 0,
                frogger_adjust: false,
                sfx_adjust: false,
                pens8: false,
                bg_prom: &self.bg_prom,
                extra_objram: &[],
            }
        }
    }

    fn pixel(fb: &Framebuffer, x: usize, y: usize) -> [u8; 4] {
        let off = (y * 256 + x) * 4;
        fb.rgba()[off..off + 4].try_into().unwrap()
    }

    #[test]
    fn pisces_bank_byte_extends_tile_codes_past_bit_8() {
        let mut f = Fixture::new();
        f.tiles[0x301] = [1; 64];
        f.vram[2 * 32] = 0x01;
        let mut p = f.params(ExtendMode::Pisces, BackgroundMode::Black);
        p.gfxbank[0] = 3;
        let mut fb = Framebuffer::new(256, 224);
        render_extended_galaxian_frame(&mut fb, &p);
        assert_eq!(pixel(&fb, 0, 0), f.palette[1]);
    }

    #[test]
    fn harem_draws_pen_zero_of_its_tiles() {
        let f = Fixture::new();
        let mut p = f.params(ExtendMode::Harem, BackgroundMode::Black);
        let mut objram = f.objram;
        objram[1] = 0x02;
        p.objram = &objram;
        let mut fb = Framebuffer::new(256, 224);
        render_extended_galaxian_frame(&mut fb, &p);
        assert_eq!(pixel(&fb, 0, 0), f.palette[8]);
    }

    #[test]
    fn stratgyx_background_is_gated_per_column_by_its_prom() {
        let mut f = Fixture::new();
        f.bg_prom = vec![0x00; 32];
        f.bg_prom[0] = 0x02;
        f.bg_prom[1] = 0x01;
        let mut p = f.params(ExtendMode::None, BackgroundMode::StratgyxProm);
        p.bg_rgb = [true, true, true];
        let mut fb = Framebuffer::new(256, 224);
        render_extended_galaxian_frame(&mut fb, &p);
        assert_eq!(pixel(&fb, 0, 0), [0x00, 0x00, 0x47, 0xFF]);
        assert_eq!(pixel(&fb, 8, 100), [0x7C, 0x3C, 0x00, 0xFF]);
        assert_eq!(pixel(&fb, 16, 223), [0x7C, 0x3C, 0x47, 0xFF]);
    }
}
