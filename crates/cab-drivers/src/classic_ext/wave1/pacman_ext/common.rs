//! Shared Pac-Man, Pengo, and Jr. Pac-Man hardware primitives:
//! ROM region reassembly (`ROM_CONTINUE` / `ROM_COPY` / `ROM_FILL` / nibble PROMs),
//! native-rate sound chip catch-up runners resampled via [`cab_sched::AudioMixer`],
//! color PROM decoders, tile/sprite decoders, and raster video renderers.
//!
//! Hardware behavior rests on audited MAME `mame0289` (`src/mame/pacman/pacman_v.cpp`,
//! `pacman.cpp`, `pengo.cpp`, `jrpacman.cpp`, `BSD-3-Clause`).

use cab_rom::LoadedRomSet;
use cab_sched::{AudioMixer, Framebuffer};
use forge_namco_wsg::NamcoWsg;
use forge_sn76489::{Kind as SnKind, Psg as Sn76489};
use forge_state::{StateIo, Stateful};
use forge_ym2149::Ym2149;

/// Z80 T-states per video frame (`18.432 MHz / 6 / 60.606061 Hz = 50,688`).
pub const Z80_CYCLES_PER_FRAME: u64 = 50_688;
/// Z80 T-states from frame start to VBLANK (`224 / 264` of frame = `43,008`).
pub const Z80_VBLANK_CYCLES: u64 = 43_008;
/// Stereo PCM output frames per video frame at `44,100 Hz` (`44,100 / 60.606061 ~= 728`).
pub const SAMPLES_PER_FRAME: usize = 728;
/// Native Namco WSG ticks per video frame (`96,000 Hz / 60.606061 Hz = 1,584` exact).
pub const WSG_TICKS_PER_FRAME: usize = 1_584;

/// A single deterministic ROM region reassembly operation matching MAME's
/// `ROM_LOAD`, `ROM_CONTINUE`, `ROM_COPY`, `ROM_FILL`, `ROM_LOAD_NIB_LOW`,
/// and `ROM_LOAD_NIB_HIGH` directives.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RomOp {
    /// Copies `len` bytes from `src_region[src_off..]` to `dst[dst_off..]`.
    Copy {
        /// Name of the loaded staging region in `LoadedRomSet`.
        src_region: &'static str,
        /// Byte offset in `src_region`.
        src_off: usize,
        /// Byte offset in the assembled output region.
        dst_off: usize,
        /// Number of bytes to copy.
        len: usize,
    },
    /// Copies `len` bytes from `dst[src_off..]` to `dst[dst_off..]` inside the region being assembled.
    SelfCopy {
        /// Source byte offset inside the assembled output region.
        src_off: usize,
        /// Destination byte offset inside the assembled output region.
        dst_off: usize,
        /// Number of bytes to copy.
        len: usize,
    },
    /// Fills `dst[dst_off..dst_off + len]` with `val`.
    Fill {
        /// Byte offset in the assembled output region.
        dst_off: usize,
        /// Number of bytes to fill.
        len: usize,
        /// Fill byte value.
        val: u8,
    },
    /// Places low nibbles (`b & 0x0F`) of `src_region[src_off..]` into `dst[dst_off..]` (OR-merged).
    NibLow {
        /// Name of the loaded staging region in `LoadedRomSet`.
        src_region: &'static str,
        /// Byte offset in `src_region`.
        src_off: usize,
        /// Byte offset in the assembled output region.
        dst_off: usize,
        /// Number of bytes to merge.
        len: usize,
    },
    /// Places low nibbles shifted high (`(b & 0x0F) << 4`) of `src_region[src_off..]` into `dst[dst_off..]` (OR-merged).
    NibHigh {
        /// Name of the loaded staging region in `LoadedRomSet`.
        src_region: &'static str,
        /// Byte offset in `src_region`.
        src_off: usize,
        /// Byte offset in the assembled output region.
        dst_off: usize,
        /// Number of bytes to merge.
        len: usize,
    },
}

/// Static reassembly plan for one named region of a ROM set that uses special MAME
/// loading directives (`ROM_CONTINUE`, `ROM_COPY`, `ROM_FILL`, `ROM_LOAD_NIB_*`).
#[derive(Clone, Copy, Debug)]
pub struct RegionPlan {
    /// Game shortname.
    pub shortname: &'static str,
    /// Logical region name (for example `"maincpu"`, `"gfx1"`, `"proms"`).
    pub region: &'static str,
    /// Target byte length of the assembled region.
    pub total_size: usize,
    /// Initial fill byte before applying `ops`.
    pub fill_byte: u8,
    /// Ordered reassembly operations.
    pub ops: &'static [RomOp],
}

/// Assembles a logical ROM region using `plans` when a special plan exists for
/// `(shortname, region)`, otherwise copying the plain region directly from `rom_set`.
///
/// # Errors
/// Returns an error if the required region or a referenced staging region is missing.
pub fn assemble_region(
    rom_set: &LoadedRomSet,
    plans: &[RegionPlan],
    region: &str,
) -> Result<Vec<u8>, String> {
    let short = rom_set.desc.shortname;
    if let Some(plan) = plans.iter().find(|p| p.shortname == short && p.region == region) {
        let mut out = vec![plan.fill_byte; plan.total_size];
        for &op in plan.ops {
            match op {
                RomOp::Copy { src_region, src_off, dst_off, len } => {
                    let src = rom_set.require_region(src_region)?;
                    let avail = src.len().saturating_sub(src_off).min(len);
                    let dst_avail = out.len().saturating_sub(dst_off).min(avail);
                    if dst_avail > 0 {
                        out[dst_off..dst_off + dst_avail]
                            .copy_from_slice(&src[src_off..src_off + dst_avail]);
                    }
                }
                RomOp::SelfCopy { src_off, dst_off, len } => {
                    let count = len
                        .min(out.len().saturating_sub(src_off))
                        .min(out.len().saturating_sub(dst_off));
                    if count > 0 {
                        out.copy_within(src_off..src_off + count, dst_off);
                    }
                }
                RomOp::Fill { dst_off, len, val } => {
                    let end = (dst_off + len).min(out.len());
                    if dst_off < end {
                        out[dst_off..end].fill(val);
                    }
                }
                RomOp::NibLow { src_region, src_off, dst_off, len } => {
                    let src = rom_set.require_region(src_region)?;
                    let count = len
                        .min(src.len().saturating_sub(src_off))
                        .min(out.len().saturating_sub(dst_off));
                    for i in 0..count {
                        out[dst_off + i] = (out[dst_off + i] & 0xF0) | (src[src_off + i] & 0x0F);
                    }
                }
                RomOp::NibHigh { src_region, src_off, dst_off, len } => {
                    let src = rom_set.require_region(src_region)?;
                    let count = len
                        .min(src.len().saturating_sub(src_off))
                        .min(out.len().saturating_sub(dst_off));
                    for i in 0..count {
                        out[dst_off + i] =
                            (out[dst_off + i] & 0x0F) | ((src[src_off + i] & 0x0F) << 4);
                    }
                }
            }
        }
        return Ok(out);
    }
    Ok(rom_set.require_region(region)?.to_vec())
}

/// Optional version of [`assemble_region`] returning `None` if neither a plan nor a plain region exists.
#[must_use]
pub fn assemble_optional_region(
    rom_set: &LoadedRomSet,
    plans: &[RegionPlan],
    region: &str,
) -> Option<Vec<u8>> {
    let short = rom_set.desc.shortname;
    if plans.iter().any(|p| p.shortname == short && p.region == region) {
        return assemble_region(rom_set, plans, region).ok();
    }
    rom_set.region(region).map(|s| s.to_vec())
}

/// Decodes a 32-byte Namco 82S123 color PROM using standard Pac-Man/Pengo RGB wiring
/// (bits 0..=2 Red 1000/470/220 ohm, bits 3..=5 Green 1000/470/220 ohm, bits 6..=7 Blue 470/220 ohm).
#[must_use]
pub fn decode_namco_32_rgb(prom: &[u8]) -> [[u8; 4]; 32] {
    crate::golden::namco_wsg::decode_namco_32_color_prom(prom)
}

/// Decodes a 32-byte Namco 82S123 color PROM with swapped Green/Blue wiring (`pacman_rbg_palette`
/// in MAME `pacman_v.cpp`: bits 0..=2 Red, bits 3..=5 Blue, bits 6..=7 Green).
#[must_use]
pub fn decode_namco_32_rbg(prom: &[u8]) -> [[u8; 4]; 32] {
    const W3: [u32; 3] = [33, 71, 151];
    const W2: [u32; 2] = [81, 174];
    let mut out = [[0, 0, 0, 0xFF]; 32];
    for (i, slot) in out.iter_mut().enumerate() {
        let byte = prom.get(i).copied().unwrap_or(0);
        let r = ((u32::from(byte & 1) * W3[0])
            + (u32::from((byte >> 1) & 1) * W3[1])
            + (u32::from((byte >> 2) & 1) * W3[2]))
            .min(255) as u8;
        let b = ((u32::from((byte >> 3) & 1) * W3[0])
            + (u32::from((byte >> 4) & 1) * W3[1])
            + (u32::from((byte >> 5) & 1) * W3[2]))
            .min(255) as u8;
        let g = ((u32::from((byte >> 6) & 1) * W2[0]) + (u32::from((byte >> 7) & 1) * W2[1]))
            .min(255) as u8;
        *slot = [r, g, b, 0xFF];
    }
    out
}

/// Extracts the 256-entry color lookup table from `proms[32..288]`.
#[must_use]
pub fn decode_color_lut(proms: &[u8]) -> [u8; 256] {
    let mut lut = [0u8; 256];
    if proms.len() > 32 {
        let count = (proms.len() - 32).min(256);
        lut[..count].copy_from_slice(&proms[32..32 + count]);
    }
    lut
}

/// Decodes standard Pac-Man / Pengo / Jr. Pac-Man 2bpp 8x8 tiles (first half of `gfx`)
/// and 16x16 sprites (second half of `gfx`).
#[must_use]
pub fn decode_tiles_and_sprites(gfx: &[u8]) -> (Vec<[u8; 64]>, Vec<[u8; 256]>) {
    let half = gfx.len() / 2;
    let tile_count = (half / 16).max(256);
    let mut tiles = vec![[0u8; 64]; tile_count];
    for (t, tile) in tiles.iter_mut().enumerate() {
        let base = t * 16;
        if base + 16 > half {
            break;
        }
        for y in 0..8usize {
            let b_left = gfx[base + 8 + y];
            let b_right = gfx[base + y];
            for bx in 0..4usize {
                let p0 = (b_left >> (7 - bx)) & 1;
                let p1 = (b_left >> (3 - bx)) & 1;
                tile[y * 8 + bx] = (p0 << 1) | p1;

                let q0 = (b_right >> (7 - bx)) & 1;
                let q1 = (b_right >> (3 - bx)) & 1;
                tile[y * 8 + 4 + bx] = (q0 << 1) | q1;
            }
        }
    }

    let spr_region = &gfx[half..];
    let spr_count = (spr_region.len() / 64).max(64);
    let mut sprites = vec![[0u8; 256]; spr_count];
    const X_BYTE_OFF: [usize; 4] = [8, 16, 24, 0];
    for (s, sprite) in sprites.iter_mut().enumerate() {
        let base = s * 64;
        if base + 64 > spr_region.len() {
            break;
        }
        for y in 0..16usize {
            let row_off = if y < 8 { y } else { 32 + (y - 8) };
            for (chunk, &x_off) in X_BYTE_OFF.iter().enumerate() {
                let byte = spr_region[base + row_off + x_off];
                for bx in 0..4usize {
                    let p0 = (byte >> (7 - bx)) & 1;
                    let p1 = (byte >> (3 - bx)) & 1;
                    sprite[y * 16 + chunk * 4 + bx] = (p0 << 1) | p1;
                }
            }
        }
    }

    (tiles, sprites)
}

/// Decodes Crush Roller set 5 (`crush4_tilelayout` / `crush4_spritelayout` in MAME `pacman.cpp`):
/// bitplane 0 is at `RGN_FRAC(1,2)` (upper half of region) and bitplane 1 is at `RGN_FRAC(0,2) + 4`.
#[must_use]
pub fn decode_crush4_tiles_and_sprites(gfx: &[u8]) -> (Vec<[u8; 64]>, Vec<[u8; 256]>) {
    let half = gfx.len() / 2;
    let quarter = gfx.len() / 4;
    let tile_count = (quarter / 16).max(256);
    let mut tiles = vec![[0u8; 64]; tile_count];
    for (t, tile) in tiles.iter_mut().enumerate() {
        let base = t * 16;
        if base + 16 > quarter || half + base + 16 > gfx.len() {
            break;
        }
        for y in 0..8usize {
            let b0_left = gfx[half + base + 8 + y];
            let b1_left = gfx[base + 8 + y];
            let b0_right = gfx[half + base + y];
            let b1_right = gfx[base + y];
            for bx in 0..4usize {
                let p0 = (b0_left >> (7 - bx)) & 1;
                let p1 = (b1_left >> (3 - bx)) & 1;
                tile[y * 8 + bx] = (p0 << 1) | p1;

                let q0 = (b0_right >> (7 - bx)) & 1;
                let q1 = (b1_right >> (3 - bx)) & 1;
                tile[y * 8 + 4 + bx] = (q0 << 1) | q1;
            }
        }
    }

    let spr_base = quarter;
    let spr_count = (quarter / 64).max(64);
    let mut sprites = vec![[0u8; 256]; spr_count];
    const X_BYTE_OFF: [usize; 4] = [8, 16, 24, 0];
    for (s, sprite) in sprites.iter_mut().enumerate() {
        let base = spr_base + s * 64;
        if base + 64 > half || half + base + 64 > gfx.len() {
            break;
        }
        for y in 0..16usize {
            let row_off = if y < 8 { y } else { 32 + (y - 8) };
            for (chunk, &x_off) in X_BYTE_OFF.iter().enumerate() {
                let b0 = gfx[half + base + row_off + x_off];
                let b1 = gfx[base + row_off + x_off];
                for bx in 0..4usize {
                    let p0 = (b0 >> (7 - bx)) & 1;
                    let p1 = (b1 >> (3 - bx)) & 1;
                    sprite[y * 16 + chunk * 4 + bx] = (p0 << 1) | p1;
                }
            }
        }
    }

    (tiles, sprites)
}

/// Decodes Ali Baba's 24x16 mystery item clock tiles from `gfx2`
/// (`alibaba_clocklayout` in MAME `pacman.cpp`).
#[must_use]
pub fn decode_alibaba_clock(gfx2: &[u8]) -> Vec<[u8; 24 * 16]> {
    let half = gfx2.len() / 2;
    let count = (half / 64).max(32);
    let mut out = vec![[0u8; 24 * 16]; count];
    for (idx, tile) in out.iter_mut().enumerate() {
        let base = idx * 64;
        if base + 64 > half || half + base + 64 > gfx2.len() {
            break;
        }
        for y in 0..16usize {
            let row_byte = if y < 8 { 32 + y } else { y - 8 };
            for x in 0..24usize {
                let col_byte = match x {
                    0..=7 => 16,
                    8..=15 => 8,
                    _ => 0,
                };
                let bit_idx = x & 7;
                let off = base + row_byte + col_byte;
                let p0 = (gfx2[half + off] >> bit_idx) & 1;
                let p1 = (gfx2[off] >> bit_idx) & 1;
                tile[y * 24 + x] = (p0 << 1) | p1;
            }
        }
    }
    out
}

/// Standard Pac-Man / Pengo `36 x 28` tilemap offset mapper (`pacman_scan_rows` in MAME `pacman_v.cpp`).
#[inline]
#[must_use]
pub const fn pacman_scan_rows(col: usize, row: usize) -> usize {
    let r = row + 2;
    let c = col.wrapping_sub(2);
    if (c & 0x20) != 0 { r + ((c & 0x1F) << 5) } else { c + (r << 5) }
}

/// Jr. Pac-Man `36 x 54` scrolling tilemap offset mapper (`jrpacman_scan_rows` in MAME `pacman_v.cpp`).
#[inline]
#[must_use]
pub const fn jrpacman_scan_rows(col: usize, row: usize) -> usize {
    let r = row + 2;
    let c = col.wrapping_sub(2);
    if (c & 0x20) != 0 {
        if (r & 0x20) != 0 { 0x77F } else { r + (((c & 0x03) | 0x38) << 5) }
    } else {
        c + (r << 5)
    }
}

/// Video configuration passed to shared Pac-Man / Pengo / Jr. Pac-Man sprite rendering.
#[derive(Clone, Copy, Debug)]
pub struct SpriteRenderParams {
    /// Character/sprite bank index (`0..=7`).
    pub spritebank: u8,
    /// Color lookup table bank bit (`0..=1`).
    pub colortablebank: u8,
    /// Palette bank bit (`0..=1`, selects `0..16` vs `16..32` in `palette_32`).
    pub palettebank: u8,
    /// Pac-Man 1-pixel offset hack for first 3 sprite slots (`1` on Pac-Man/Jr, `0` on Pengo/Birdiy).
    pub xoffsethack: i32,
    /// Mirrored sprite axes flag (`true` for Birdiy only).
    pub inv_spr: bool,
    /// Horizontal clip bounds `(min_x, max_x_exclusive)`.
    pub clip_x: (i32, i32),
}

/// Renders the 8 hardware 16x16 sprites onto `fb` (`288 x 224`) in exact MAME back-to-front
/// priority order (`pacman_state::draw_sprites` in `pacman_v.cpp`).
#[allow(clippy::too_many_arguments)]
pub fn render_pacman_sprites(
    fb: &mut Framebuffer,
    spriteram: &[u8; 16],
    spriteram2: &[u8; 16],
    sprites: &[[u8; 256]],
    palette_32: &[[u8; 4]; 32],
    color_lut: &[u8; 256],
    params: SpriteRenderParams,
) {
    if sprites.is_empty() {
        return;
    }
    let rgba = fb.rgba_mut();
    let pal_bank_bit = usize::from(params.palettebank & 1) << 4;
    let clut_bank_bit = usize::from(params.colortablebank & 1) << 5;
    let spr_bank = usize::from(params.spritebank) << 6;
    let (clip_min_x, clip_max_x) = params.clip_x;

    for idx in (0..8usize).rev() {
        let offs = idx * 2;
        let code = (usize::from(spriteram[offs] >> 2) | spr_bank) % sprites.len();
        let fx = ((spriteram[offs] & 1) != 0) ^ params.inv_spr;
        let fy = ((spriteram[offs] & 2) != 0) ^ params.inv_spr;
        let color = usize::from(spriteram[offs + 1] & 0x1F) | clut_bank_bit;
        let lut_base = (color & 0x3F) * 4;

        let (sx_base, sy_base_raw) = if params.inv_spr {
            (i32::from(spriteram2[offs + 1]), 240 - i32::from(spriteram2[offs]))
        } else {
            (272 - i32::from(spriteram2[offs + 1]), i32::from(spriteram2[offs]) - 31)
        };
        let sy_base = sy_base_raw + if offs <= 4 { params.xoffsethack } else { 0 };
        let sprite = &sprites[code];

        for wrap_x in [sx_base, sx_base - 256] {
            for py in 0..16usize {
                let dy = sy_base + py as i32;
                if !(0..224).contains(&dy) {
                    continue;
                }
                let src_y = if fy { 15 - py } else { py };
                let row_ptr = (dy as usize) * 288 * 4;
                for px_i in 0..16usize {
                    let dx = wrap_x + px_i as i32;
                    if dx < clip_min_x || dx >= clip_max_x {
                        continue;
                    }
                    let src_x = if fx { 15 - px_i } else { px_i };
                    let pen = usize::from(sprite[src_y * 16 + src_x]);
                    let raw_pal = usize::from(color_lut[lut_base + pen] & 0x0F);
                    if raw_pal == 0 {
                        continue;
                    }
                    let px = palette_32[pal_bank_bit | raw_pal];
                    let off = row_ptr + (dx as usize) * 4;
                    rgba[off..off + 4].copy_from_slice(&px);
                }
            }
        }
    }
}

/// Renders the standard `36 x 28` Pac-Man / Pengo tilemap onto `fb` (`288 x 224`).
#[allow(clippy::too_many_arguments)]
pub fn render_standard_tilemap(
    fb: &mut Framebuffer,
    vram: &[u8; 0x0400],
    cram: &[u8; 0x0400],
    tiles: &[[u8; 64]],
    palette_32: &[[u8; 4]; 32],
    color_lut: &[u8; 256],
    charbank: u8,
    colortablebank: u8,
    palettebank: u8,
    flip_screen: bool,
) {
    if tiles.is_empty() {
        return;
    }
    let rgba = fb.rgba_mut();
    let pal_bank_bit = usize::from(palettebank & 1) << 4;
    let clut_bank_bit = usize::from(colortablebank & 1) << 5;
    let bank_base = usize::from(charbank) << 8;

    for row in 0..28usize {
        for col in 0..36usize {
            let offs = pacman_scan_rows(col, row);
            let code = (usize::from(vram[offs]) | bank_base) % tiles.len();
            let color = usize::from(cram[offs] & 0x1F) | clut_bank_bit;
            let tile = &tiles[code];
            let lut_base = (color & 0x3F) * 4;

            let dst_col = if flip_screen { 35 - col } else { col };
            let dst_row = if flip_screen { 27 - row } else { row };

            for ty in 0..8usize {
                let sy = dst_row * 8 + if flip_screen { 7 - ty } else { ty };
                let row_ptr = sy * 288 * 4;
                for tx in 0..8usize {
                    let sx = dst_col * 8 + if flip_screen { 7 - tx } else { tx };
                    let pen = usize::from(tile[ty * 8 + tx]);
                    let raw_pal = usize::from(color_lut[lut_base + pen] & 0x0F);
                    let px = palette_32[pal_bank_bit | raw_pal];
                    let off = row_ptr + sx * 4;
                    rgba[off..off + 4].copy_from_slice(&px);
                }
            }
        }
    }
}

/// Renders Jr. Pac-Man's `36 x 54` scrolling tilemap (`288 x 224` visible) with optional
/// transparent-pen-0 priority overlay (`bgpriority`).
#[allow(clippy::too_many_arguments)]
pub fn render_jrpacman_tilemap(
    fb: &mut Framebuffer,
    vram: &[u8; 0x0800],
    tiles: &[[u8; 64]],
    palette_32: &[[u8; 4]; 32],
    color_lut: &[u8; 256],
    charbank: u8,
    colortablebank: u8,
    palettebank: u8,
    scroll: u8,
    flip_screen: bool,
    transparent_pen0: bool,
) {
    if tiles.is_empty() {
        return;
    }
    let rgba = fb.rgba_mut();
    let pal_bank_bit = usize::from(palettebank & 1) << 4;
    let clut_bank_bit = usize::from(colortablebank & 1) << 5;
    let bank_base = usize::from(charbank & 1) << 8;
    const MAP_H: usize = 54 * 8; // 432 pixels

    for sy in 0..224usize {
        let row_ptr = sy * 288 * 4;
        for sx in 0..288usize {
            let ux = if flip_screen { 287 - sx } else { sx };
            let uy_base = if flip_screen { 223 - sy } else { sy };
            let col = ux >> 3;
            let scrolly = if (2..34).contains(&col) { usize::from(scroll) } else { 0 };
            let uy = (uy_base + scrolly) % MAP_H;
            let row = uy >> 3;
            let tx = ux & 7;
            let ty = uy & 7;

            let tile_idx = jrpacman_scan_rows(col, row);
            let color_idx = if tile_idx < 1792 { tile_idx & 0x1F } else { tile_idx + 0x80 };
            let code = (usize::from(vram[tile_idx]) | bank_base) % tiles.len();
            let pen = usize::from(tiles[code][ty * 8 + tx]);
            if transparent_pen0 && pen == 0 {
                continue;
            }
            let color = usize::from(vram[color_idx & 0x7FF] & 0x1F) | clut_bank_bit;
            let lut_base = (color & 0x3F) * 4;
            let raw_pal = usize::from(color_lut[lut_base + pen] & 0x0F);
            let px = palette_32[pal_bank_bit | raw_pal];
            let off = row_ptr + sx * 4;
            rgba[off..off + 4].copy_from_slice(&px);
        }
    }
}

/// Renders S2650 Pac-Man hardware (`drivfrcp`, `8bpm`, `porky`) `32 x 32` per-column
/// scrolling tilemap and sprites onto a `256 x 224` framebuffer (visible rows `16..240`).
#[allow(clippy::too_many_arguments)]
pub fn render_s2650_video(
    fb: &mut Framebuffer,
    vram: &[u8; 0x0400],
    cram: &[u8; 0x0020],
    scroll_cols: &[u8; 0x0020],
    tile_banks: &[u8; 0x0020],
    spriteram: &[u8; 16],
    spriteram2: &[u8; 16],
    s2650_spriteram: &[u8; 16],
    tiles: &[[u8; 64]],
    sprites: &[[u8; 256]],
    palette_32: &[[u8; 4]; 32],
    color_lut: &[u8; 256],
    flip_screen: bool,
) {
    let rgba = fb.rgba_mut();
    if !tiles.is_empty() {
        for sy in 0..224usize {
            let row_ptr = sy * 256 * 4;
            // Visible area is y = 16..240 in the 256x256 tilemap.
            let vis_y = sy + 16;
            for sx in 0..256usize {
                let ux = if flip_screen { 255 - sx } else { sx };
                let uy_base = if flip_screen { 255 - vis_y } else { vis_y };
                let col = ux >> 3;
                let uy = (uy_base + usize::from(scroll_cols[col])) & 0xFF;
                let row = uy >> 3;
                let tile_idx = (row << 5) | col;
                let colbank = usize::from(tile_banks[col] & 0x03);
                let code = (usize::from(vram[tile_idx]) + (colbank << 8)) % tiles.len();
                let color = usize::from(cram[col] & 0x1F);
                let pen = usize::from(tiles[code][(uy & 7) * 8 + (ux & 7)]);
                let raw_pal = usize::from(color_lut[color * 4 + pen] & 0x0F);
                let px = palette_32[raw_pal];
                let off = row_ptr + sx * 4;
                rgba[off..off + 4].copy_from_slice(&px);
            }
        }
    }

    if sprites.is_empty() {
        return;
    }
    for idx in (0..8usize).rev() {
        let offs = idx * 2;
        let code = (usize::from(spriteram[offs] >> 2)
            | (usize::from(s2650_spriteram[offs] & 0x03) << 6))
            % sprites.len();
        let fx = (spriteram[offs] & 1) != 0;
        let fy = (spriteram[offs] & 2) != 0;
        let color = usize::from(spriteram[offs + 1] & 0x1F);
        let sx_base = 255 - i32::from(spriteram2[offs + 1]);
        let sy_base = i32::from(spriteram2[offs]) - 15 + if offs <= 4 { 1 } else { 0 };
        let sprite = &sprites[code];
        let lut_base = color * 4;

        for py in 0..16usize {
            let map_y = sy_base + py as i32;
            let dy = map_y - 16;
            if !(0..224).contains(&dy) {
                continue;
            }
            let src_y = if fy { 15 - py } else { py };
            let row_ptr = (dy as usize) * 256 * 4;
            for px_i in 0..16usize {
                let dx = sx_base + px_i as i32;
                if !(0..256).contains(&dx) {
                    continue;
                }
                let src_x = if fx { 15 - px_i } else { px_i };
                let pen = usize::from(sprite[src_y * 16 + src_x]);
                let raw_pal = usize::from(color_lut[lut_base + pen] & 0x0F);
                if raw_pal == 0 {
                    continue;
                }
                let px = palette_32[raw_pal];
                let off = row_ptr + (dx as usize) * 4;
                rgba[off..off + 4].copy_from_slice(&px);
            }
        }
    }
}

/// Renders Ali Baba's 24x16 mystery item clock overlay (`alibaba_state::draw_clock` in `pacman_v.cpp`).
pub fn render_alibaba_clock(
    fb: &mut Framebuffer,
    clock_tiles: &[[u8; 24 * 16]],
    palette_32: &[[u8; 4]; 32],
    color_lut: &[u8; 256],
    mystery_clock: u8,
    flip_screen: bool,
) {
    if clock_tiles.is_empty() {
        return;
    }
    let rgba = fb.rgba_mut();
    let draw_one = |rgba: &mut [u8], code: usize, x: i32, y: i32, fx: bool, fy: bool| {
        let tile = &clock_tiles[code % clock_tiles.len()];
        let lut_base = 4; // color = 1
        for py in 0..16usize {
            let dy = y + py as i32;
            if !(0..224).contains(&dy) {
                continue;
            }
            let sy = if fy { 15 - py } else { py };
            let row_ptr = (dy as usize) * 288 * 4;
            for px_i in 0..24usize {
                let dx = x + px_i as i32;
                if !(0..288).contains(&dx) {
                    continue;
                }
                let sx = if fx { 23 - px_i } else { px_i };
                let pen = usize::from(tile[sy * 24 + sx]);
                if pen == 0 {
                    continue;
                }
                let raw_pal = usize::from(color_lut[lut_base + pen] & 0x0F);
                let px = palette_32[raw_pal];
                let off = row_ptr + (dx as usize) * 4;
                rgba[off..off + 4].copy_from_slice(&px);
            }
        }
    };

    if mystery_clock <= 16 {
        let (x, y) = if flip_screen { (264 - 120, 208 - 112) } else { (120, 112) };
        draw_one(rgba, 0x1F, x, y, false, false);
    }

    let base_y = 96 + i32::from(mystery_clock & 0x10);
    let (x, y) = if flip_screen { (264 - 120, 208 - base_y) } else { (120, base_y) };
    draw_one(rgba, usize::from(mystery_clock ^ 0x1F), x, y, flip_screen, flip_screen);
}

/// Native `96,000 Hz` Namco WSG catch-up runner synchronized to Z80 T-states (`3.072 MHz / 32`).
///
/// Generates one native `96,000 Hz` sample every 32 Z80 cycles (`1,584` samples per frame)
/// and feeds them directly into [`AudioMixer::mix_resampled_mono`].
#[derive(Clone, Debug)]
pub struct WsgRunner {
    wsg: NamcoWsg,
    last_tick: u64,
    frame_buf: Vec<i16>,
}

impl WsgRunner {
    /// Creates a new 3-voice WSG runner initialized from the 256-byte waveform PROM.
    #[must_use]
    pub fn new(wave_prom: &[u8]) -> Self {
        let mut wsg = NamcoWsg::new_3voice(wave_prom);
        wsg.set_enabled(false);
        Self { wsg, last_tick: 0, frame_buf: Vec::with_capacity(WSG_TICKS_PER_FRAME + 64) }
    }

    /// Resets WSG state and tick counters.
    pub fn reset(&mut self) {
        self.wsg.reset(false);
        self.last_tick = 0;
        self.frame_buf.clear();
    }

    /// Starts collecting native `96 kHz` samples for a new video frame beginning at `start_cycle`.
    pub fn begin_frame(&mut self, start_cycle: u64) {
        self.frame_buf.clear();
        self.last_tick = start_cycle / 32;
    }

    /// Catches the WSG up to `z80_cycle`, recording native `96 kHz` ticks into the frame buffer.
    #[inline]
    pub fn catch_up(&mut self, z80_cycle: u64) {
        let target = z80_cycle / 32;
        if target > self.last_tick {
            let count = (target - self.last_tick).min(WSG_TICKS_PER_FRAME as u64 * 4);
            for _ in 0..count {
                let raw = self.wsg.tick_96khz();
                let s = (raw * 64).clamp(-32_768, 32_767) as i16;
                self.frame_buf.push(s);
            }
            self.last_tick = target;
        }
    }

    /// Writes a 4-bit WSG register at exact Z80 cycle `at`.
    #[inline]
    pub fn write_reg(&mut self, offset: usize, value: u8, at: u64) {
        self.catch_up(at);
        self.wsg.write_reg(offset, value);
    }

    /// Updates master sound output enable at exact Z80 cycle `at`.
    #[inline]
    pub fn set_enabled(&mut self, enabled: bool, at: u64) {
        self.catch_up(at);
        self.wsg.set_enabled(enabled);
    }

    /// Finishes the frame at `end_cycle` and resamples native `96 kHz` ticks into `mixer`.
    pub fn finish_frame(&mut self, end_cycle: u64, mixer: &mut AudioMixer, render_audio: bool) {
        self.catch_up(end_cycle);
        if render_audio && !self.frame_buf.is_empty() {
            mixer.mix_resampled_mono(&self.frame_buf, 256);
        }
    }
}

impl Stateful for WsgRunner {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"WSGR", 1, |io, _| {
            self.wsg.state(io);
            self.last_tick.state(io);
        });
    }
}

/// Native-rate AY-3-8910 / AY-3-8912 catch-up runner (`1,789,750 Hz`, stepped every 8 clocks =
/// `223,718.75 Hz` native PSG output rate) resampled via [`AudioMixer::mix_resampled_mono`].
#[derive(Clone, Debug)]
pub struct AyRunner {
    ay: Ym2149,
    address_latch: u8,
    clock_hz: u64,
    cpu_clock_hz: u64,
    last_step: u64,
    frame_buf: Vec<i16>,
}

impl AyRunner {
    /// Creates a new AY-3-8910/8912 runner clocked at `clock_hz` synchronized to `cpu_clock_hz`.
    #[must_use]
    pub fn new(clock_hz: u64, cpu_clock_hz: u64) -> Self {
        Self {
            ay: Ym2149::ay38910(),
            address_latch: 0,
            clock_hz,
            cpu_clock_hz,
            last_step: 0,
            frame_buf: Vec::with_capacity(4096),
        }
    }

    /// Resets AY state and timing counters.
    pub fn reset(&mut self) {
        self.ay = Ym2149::ay38910();
        self.address_latch = 0;
        self.last_step = 0;
        self.frame_buf.clear();
    }

    /// Sets Port A external input byte (used by `crushs` to read `DSW2`).
    #[inline]
    pub fn set_port_a(&mut self, value: u8) {
        self.ay.set_port_a(value);
    }

    #[inline]
    fn step_for_cycle(&self, cpu_cycle: u64) -> u64 {
        // AY-3-8910 internal generator steps at clock_hz / 8.
        ((u128::from(cpu_cycle) * u128::from(self.clock_hz)) / (u128::from(self.cpu_clock_hz) * 8))
            as u64
    }

    /// Prepares the runner for a new video frame starting at `start_cycle`.
    pub fn begin_frame(&mut self, start_cycle: u64) {
        self.frame_buf.clear();
        self.last_step = self.step_for_cycle(start_cycle);
    }

    /// Catches the AY chip up to `cpu_cycle`, recording native step samples.
    #[inline]
    pub fn catch_up(&mut self, cpu_cycle: u64) {
        let target = self.step_for_cycle(cpu_cycle);
        if target > self.last_step {
            let count = (target - self.last_step).min(16_384);
            for _ in 0..count {
                self.ay.clock_many(8);
                let sample = (self.ay.output() * 24_000.0).clamp(-32_768.0, 32_767.0) as i16;
                self.frame_buf.push(sample);
            }
            self.last_step = target;
        }
    }

    /// Latches AY register address at `at`.
    #[inline]
    pub fn write_address(&mut self, reg: u8, at: u64) {
        self.catch_up(at);
        self.address_latch = reg & 0x0F;
    }

    /// Writes AY data to the latched register at `at`.
    #[inline]
    pub fn write_data(&mut self, val: u8, at: u64) {
        self.catch_up(at);
        self.ay.write(self.address_latch, val);
    }

    /// Reads the currently latched AY register (including Port A input).
    #[inline]
    #[must_use]
    pub fn read_data(&self) -> u8 {
        self.ay.read(self.address_latch)
    }

    /// Finishes the frame at `end_cycle` and resamples native AY samples into `mixer`.
    pub fn finish_frame(
        &mut self,
        end_cycle: u64,
        mixer: &mut AudioMixer,
        gain_q8: i32,
        render_audio: bool,
    ) {
        self.catch_up(end_cycle);
        if render_audio && !self.frame_buf.is_empty() {
            mixer.mix_resampled_mono(&self.frame_buf, gain_q8);
        }
    }
}

impl Stateful for AyRunner {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"AYRN", 1, |io, _| {
            self.ay.state(io);
            self.address_latch.state(io);
            self.last_step.state(io);
        });
    }
}

/// Native-rate TI SN76489 / SN76496 catch-up runner resampled via [`AudioMixer::mix_resampled_mono`].
#[derive(Clone, Debug)]
pub struct SnRunner {
    psg: Sn76489,
    clock_hz: u64,
    cpu_clock_hz: u64,
    mono_buf: Vec<i16>,
}

impl SnRunner {
    /// Creates a new SN76489/SN76496 runner clocked at `clock_hz` synchronized to `cpu_clock_hz`.
    #[must_use]
    pub fn new(clock_hz: u64, cpu_clock_hz: u64) -> Self {
        Self {
            psg: Sn76489::new(SnKind::Ti),
            clock_hz,
            cpu_clock_hz,
            mono_buf: Vec::with_capacity(1024),
        }
    }

    /// Resets the PSG and clears buffered samples.
    pub fn reset(&mut self) {
        self.psg = Sn76489::new(SnKind::Ti);
        self.mono_buf.clear();
    }

    #[inline]
    fn psg_clock(&self, cpu_cycle: u64) -> u64 {
        ((u128::from(cpu_cycle) * u128::from(self.clock_hz)) / u128::from(self.cpu_clock_hz)) as u64
    }

    /// Clears per-frame sample buffer before CPU execution.
    pub fn begin_frame(&mut self) {
        self.psg.clear();
        self.mono_buf.clear();
    }

    /// Writes a byte to the SN76496 at CPU cycle `at`.
    #[inline]
    pub fn write(&mut self, value: u8, at: u64) {
        let t = self.psg_clock(at);
        let _ = self.psg.write(value, t);
    }

    /// Runs the PSG to `end_cycle` and resamples its native-rate output into `mixer`.
    pub fn finish_frame(
        &mut self,
        end_cycle: u64,
        mixer: &mut AudioMixer,
        gain_q8: i32,
        render_audio: bool,
    ) {
        let t = self.psg_clock(end_cycle);
        self.psg.run_to(t);
        if render_audio {
            self.mono_buf.clear();
            for pair in self.psg.samples().as_chunks::<2>().0 {
                self.mono_buf.push(pair[0]);
            }
            if !self.mono_buf.is_empty() {
                mixer.mix_resampled_mono(&self.mono_buf, gain_q8);
            }
        }
        self.psg.clear();
    }
}

impl Stateful for SnRunner {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"SNRN", 1, |io, _| {
            self.psg.state(io);
        });
    }
}
