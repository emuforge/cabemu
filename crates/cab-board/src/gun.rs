//! Light-gun aim shared by every gun board, and the sight drawn over the picture.
//!
//! Each player's aim is a point in the picture the player sees, in fixed point: `0` is the
//! left or top edge and [`AIM_ONE`] the right or bottom one. The stick's position is the aim:
//! centred is the middle of the picture, pushed fully to a corner is that corner. The round
//! stick gate is first stretched onto a square (the elliptical grid mapping), so the
//! diagonals reach the corners, then onto the picture's width and height, so every pixel can
//! be aimed at. Either stick aims, the one pushed further winning; a small dead zone keeps a
//! resting stick on the centre. The mouse puts the aim where it points, and it stays there
//! until a stick is pushed. `cabemu-core` keeps one [`GunAim`] per player, aims it once a
//! frame and hands each board a [`GunInput`] in the board's own (unrotated) picture, which the
//! board maps to its own ADC or counter range.

use crate::{ArcadePad, ControlHint};
use cab_sched::RotationAngle;
use forge_state::{StateIo, Stateful};

/// The right or bottom edge of the picture in aim units (the left or top edge is `0`).
pub const AIM_ONE: i32 = 1 << 16;

/// Full stick deflection.
const STICK_MAX: f64 = 32_767.0;

/// How a stick reading becomes an aim: the Light-Gun Dead Zone and Light-Gun Edge settings.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StickTuning {
    /// Stick radius read as centred, in percent of full travel (`0..=20`).
    pub dead_zone_pct: u8,
    /// Outer band of travel read as the edge, in percent (`0..=15`): real gates fall a little
    /// short of full travel, and near the corners the square mapping is steep.
    pub edge_pct: u8,
}

impl Default for StickTuning {
    fn default() -> Self {
        Self { dead_zone_pct: 6, edge_pct: 4 }
    }
}

impl StickTuning {
    /// The dead zone's radius and the radius read as the edge, in stick units.
    fn radii(self) -> (f64, f64) {
        let dead = STICK_MAX * f64::from(self.dead_zone_pct.min(20)) / 100.0;
        let full = STICK_MAX * f64::from(100 - self.edge_pct.min(15)) / 100.0;
        (dead, full.max(dead + 1.0))
    }
}
/// Analog trigger pressure (`0..=255`) that counts as pulled.
pub const TRIGGER_PULLED: u8 = 64;

/// One player's aim, kept from frame to frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GunAim {
    x: i32,
    y: i32,
}

impl Default for GunAim {
    fn default() -> Self {
        Self::CENTRE
    }
}

impl GunAim {
    /// The middle of the picture.
    pub const CENTRE: Self = Self { x: AIM_ONE / 2, y: AIM_ONE / 2 };

    /// Horizontal aim, `0..=AIM_ONE`, in the picture the player sees.
    #[inline]
    #[must_use]
    pub const fn x(self) -> i32 {
        self.x
    }

    /// Vertical aim, `0..=AIM_ONE` from the top, in the picture the player sees.
    #[inline]
    #[must_use]
    pub const fn y(self) -> i32 {
        self.y
    }

    /// Puts the aim where the mouse points (`0.0..=1.0` across and down the picture).
    pub fn point_at(&mut self, x: f32, y: f32) {
        self.x = to_aim(f64::from(x));
        self.y = to_aim(f64::from(y));
    }

    /// Puts the aim where the sticks in `axes` point (`[left_x, left_y, right_x, right_y]`,
    /// up above zero), the stick pushed further winning, with `tuning`'s dead zone and edge.
    /// Returns `false`, leaving the aim, when both rest in the dead zone.
    pub fn follow_stick(&mut self, axes: [i16; 4], tuning: StickTuning) -> bool {
        let (lx, ly) = (f64::from(axes[0]), f64::from(axes[1]));
        let (rx, ry) = (f64::from(axes[2]), f64::from(axes[3]));
        let (sx, sy) = if rx * rx + ry * ry > lx * lx + ly * ly { (rx, ry) } else { (lx, ly) };
        let Some((u, v)) = stick_to_square(sx, sy, tuning) else {
            return false;
        };
        self.x = to_aim((u + 1.0) / 2.0);
        self.y = to_aim((1.0 - v) / 2.0);
        true
    }

    /// The aim in the board's own picture, when the picture the player sees is that one turned
    /// by `angle` (as `cab_sched::Rotator` turns it).
    #[must_use]
    pub const fn native(self, angle: RotationAngle) -> (i32, i32) {
        let (x, y) = (self.x, self.y);
        match angle {
            RotationAngle::Deg0 => (x, y),
            RotationAngle::Deg90Cw => (y, AIM_ONE - x),
            RotationAngle::Deg180 => (AIM_ONE - x, AIM_ONE - y),
            RotationAngle::Deg270Cw => (AIM_ONE - y, x),
        }
    }
}

impl Stateful for GunAim {
    fn state(&mut self, io: &mut StateIo) {
        self.x.state(io);
        self.y.state(io);
        if io.loading() {
            self.x = self.x.clamp(0, AIM_ONE);
            self.y = self.y.clamp(0, AIM_ONE);
        }
    }
}

fn to_aim(v: f64) -> i32 {
    (v.clamp(0.0, 1.0) * f64::from(AIM_ONE)).round() as i32
}

/// A stick position (`-32_767..=32_767` each way) on the unit square, `None` in the dead zone.
/// The radius between the dead zone and the edge band is stretched to `0..=1` (beyond is
/// the edge), and the disc is then mapped onto the square by the elliptical grid
/// mapping (Fong, "Analytical Methods for Squaring the Disc", 2014): the axes reach the edge
/// midpoints and the diagonals the corners. Square roots are exactly rounded (IEEE 754), so the
/// result is the same on every host.
fn stick_to_square(sx: f64, sy: f64, tuning: StickTuning) -> Option<(f64, f64)> {
    let (dead, full) = tuning.radii();
    let r = (sx * sx + sy * sy).sqrt();
    if r <= dead || r == 0.0 {
        return None;
    }
    let k = ((r - dead) / (full - dead)).min(1.0) / r;
    let (u, v) = (sx * k, sy * k);
    let (uu, vv) = (u * u, v * v);
    let t = 2.0 * std::f64::consts::SQRT_2;
    let half_root = |a: f64| 0.5 * a.max(0.0).sqrt();
    let x = half_root(2.0 + uu - vv + t * u) - half_root(2.0 + uu - vv - t * u);
    let y = half_root(2.0 - uu + vv + t * v) - half_root(2.0 - uu + vv - t * v);
    Some((x.clamp(-1.0, 1.0), y.clamp(-1.0, 1.0)))
}

/// What a board reads of one player's gun in a frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GunInput {
    /// Horizontal aim in the board's own picture, `0..=AIM_ONE` from the left edge.
    pub x: i32,
    /// Vertical aim in the board's own picture, `0..=AIM_ONE` from the top edge.
    pub y: i32,
    /// Trigger: `BTN1`, `R2`, or the left mouse button for player 1.
    pub fire: bool,
    /// The gun's second button (grenade, bomb or reload): `BTN2`, `L2`, or the right mouse
    /// button for player 1.
    pub second: bool,
    /// A shot off the screen, which reloads in games that reload that way: `BTN3`.
    pub off_screen: bool,
}

impl Default for GunInput {
    fn default() -> Self {
        Self { x: AIM_ONE / 2, y: AIM_ONE / 2, fire: false, second: false, off_screen: false }
    }
}

impl GunInput {
    /// Reads player `player`'s buttons. The mouse buttons count for player 1.
    #[must_use]
    pub fn buttons(
        (x, y): (i32, i32),
        pad: ArcadePad,
        triggers: [u8; 2],
        mouse: Option<(bool, bool)>,
    ) -> Self {
        let (left, right) = mouse.unwrap_or((false, false));
        Self {
            x,
            y,
            fire: pad.has(ArcadePad::BTN1) || triggers[1] >= TRIGGER_PULLED || left,
            second: pad.has(ArcadePad::BTN2) || triggers[0] >= TRIGGER_PULLED || right,
            off_screen: pad.has(ArcadePad::BTN3),
        }
    }

    /// Horizontal aim as `0.0..=1.0`.
    #[inline]
    #[must_use]
    pub fn norm_x(&self) -> f32 {
        self.x as f32 / AIM_ONE as f32
    }

    /// Vertical aim as `0.0..=1.0`.
    #[inline]
    #[must_use]
    pub fn norm_y(&self) -> f32 {
        self.y as f32 / AIM_ONE as f32
    }

    /// The aim mapped linearly onto `left..=right` (either way round), rounded to nearest.
    #[inline]
    #[must_use]
    pub const fn scale_x(&self, left: i32, right: i32) -> i32 {
        scale(self.x, left, right)
    }

    /// The aim mapped linearly onto `top..=bottom` (either way round), rounded to nearest.
    #[inline]
    #[must_use]
    pub const fn scale_y(&self, top: i32, bottom: i32) -> i32 {
        scale(self.y, top, bottom)
    }

    /// The pixel column the aim is on in a picture `width` wide: where the sight is drawn.
    #[inline]
    #[must_use]
    pub const fn pixel_x(&self, width: u32) -> i32 {
        scale(self.x, 0, width as i32 - 1)
    }

    /// The pixel row the aim is on in a picture `height` high: where the sight is drawn.
    #[inline]
    #[must_use]
    pub const fn pixel_y(&self, height: u32) -> i32 {
        scale(self.y, 0, height as i32 - 1)
    }

    /// Whether the gun shoots off the screen this frame: `BTN3`, or also the second button in a
    /// game where that button is the reload (`second_reloads`).
    #[inline]
    #[must_use]
    pub const fn shoots_off_screen(&self, second_reloads: bool) -> bool {
        self.off_screen || (second_reloads && self.second)
    }

    /// Whether the trigger is held, counting a shot off the screen.
    #[inline]
    #[must_use]
    pub const fn trigger(&self, second_reloads: bool) -> bool {
        self.fire || self.shoots_off_screen(second_reloads)
    }
}

const fn scale(at: i32, lo: i32, hi: i32) -> i32 {
    let span = (hi as i64) - (lo as i64);
    let num = span * at as i64;
    let half = (AIM_ONE / 2) as i64;
    let q = if num >= 0 { (num + half) >> 16 } else { -((-num + half) >> 16) };
    (lo as i64 + q) as i32
}

/// Each player's sight colour (red, blue, green, yellow).
const SIGHT_COLOURS: [[u8; 3]; 4] = [[255, 48, 48], [64, 140, 255], [64, 230, 64], [255, 220, 0]];

/// Draws player `player`'s sight centred on pixel `(cx, cy)` of a packed RGBA8888 picture:
/// a dot and four arms in the player's colour, outlined in black, sized to the picture and
/// clipped at its edges.
pub fn draw_sight(rgba: &mut [u8], width: u32, height: u32, cx: i32, cy: i32, player: usize) {
    let (w, h) = (width as i32, height as i32);
    if w <= 0 || h <= 0 || rgba.len() < (w as usize) * (h as usize) * 4 {
        return;
    }
    let arm = (w.min(h) / 28).clamp(5, 14);
    let colour = SIGHT_COLOURS[player & 3];
    let mut put = |x: i32, y: i32, c: [u8; 3]| {
        if x >= 0 && y >= 0 && x < w && y < h {
            let i = ((y * w + x) * 4) as usize;
            rgba[i..i + 3].copy_from_slice(&c);
        }
    };
    let marks = |paint: &mut dyn FnMut(i32, i32)| {
        paint(cx, cy);
        for d in 3..=arm {
            paint(cx - d, cy);
            paint(cx + d, cy);
            paint(cx, cy - d);
            paint(cx, cy + d);
        }
    };
    marks(&mut |x, y| {
        for (ox, oy) in [(-1, -1), (0, -1), (1, -1), (-1, 0), (1, 0), (-1, 1), (0, 1), (1, 1)] {
            put(x + ox, y + oy, [0, 0, 0]);
        }
    });
    marks(&mut |x, y| put(x, y, colour));
    put(cx, cy, [255, 255, 255]);
}

/// The menu's hints for a gun game: the stick's position is the aim (the right stick's where
/// `right_stick`), and `second` when the gun has a second button.
#[must_use]
pub fn hints(right_stick: bool, second: bool) -> Vec<ControlHint> {
    let stick = if right_stick { "Right stick" } else { "Left stick" };
    let mut out = vec![(stick, "aim (where it points)"), ("R2 or A", "fire")];
    if second {
        out.push(("L2 or B", "button 2"));
    }
    out.push(("X", "shoot off screen"));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Where a stick reading puts a centred aim, as `(x, y)` in aim units.
    fn aim_of(axes: [i16; 4]) -> (i32, i32) {
        let mut aim = GunAim::CENTRE;
        aim.follow_stick(axes, StickTuning::default());
        (aim.x(), aim.y())
    }

    #[test]
    fn a_resting_stick_leaves_the_aim_where_it_is() {
        let mut aim = GunAim { x: 100, y: 200 };
        assert!(!aim.follow_stick([1_300, -1_300, -1_000, 900], StickTuning::default()));
        assert_eq!((aim.x(), aim.y()), (100, 200));
    }

    #[test]
    fn the_stick_position_is_the_aim_and_up_is_the_top() {
        let (one, half) = (AIM_ONE, AIM_ONE / 2);
        assert_eq!(aim_of([32_767, 0, 0, 0]), (one, half));
        assert_eq!(aim_of([-32_767, 0, 0, 0]), (0, half));
        assert_eq!(aim_of([0, 32_767, 0, 0]), (half, 0));
        assert_eq!(aim_of([0, -32_767, 0, 0]), (half, one));
        // Just past the dead zone, the aim is just off the centre: no jump.
        let (x, y) = aim_of([2_400, 0, 0, 0]);
        assert!(x > half && x < half + AIM_ONE / 50 && y == half, "{x}");
    }

    #[test]
    fn the_diagonals_of_a_round_gate_reach_the_corners() {
        let d = (32_767.0 * std::f64::consts::FRAC_1_SQRT_2) as i16;
        for (sx, sy, corner) in [
            (d, -d, (AIM_ONE, AIM_ONE)),
            (-d, d, (0, 0)),
            (d, d, (AIM_ONE, 0)),
            (-d, -d, (0, AIM_ONE)),
        ] {
            let (x, y) = aim_of([sx, sy, 0, 0]);
            assert!((x - corner.0).abs() <= 80 && (y - corner.1).abs() <= 80, "{sx} {sy}: {x} {y}");
        }
        // A square-gated pad that reports both axes in full reads as the corner too.
        assert_eq!(aim_of([32_767, 32_767, 0, 0]), (AIM_ONE, 0));
    }

    #[test]
    fn the_mapping_keeps_order_along_each_axis() {
        let mut last = -1;
        for d in (2_100..=32_767).step_by(500) {
            let (x, _) = aim_of([d as i16, 12_000, 0, 0]);
            assert!(x >= last, "{d}");
            last = x;
        }
    }

    #[test]
    fn the_stick_pushed_further_wins() {
        assert_eq!(aim_of([4_000, 0, -32_767, 0]), (0, AIM_ONE / 2));
        assert_eq!(aim_of([32_767, 0, -4_000, 0]), (AIM_ONE, AIM_ONE / 2));
    }

    #[test]
    fn the_mouse_puts_the_aim_where_it_points() {
        let mut aim = GunAim::CENTRE;
        aim.point_at(0.25, 1.5);
        assert_eq!((aim.x(), aim.y()), (AIM_ONE / 4, AIM_ONE));
    }

    #[test]
    fn the_aim_turns_with_the_picture() {
        let aim = GunAim { x: AIM_ONE / 4, y: 0 };
        assert_eq!(aim.native(RotationAngle::Deg0), (AIM_ONE / 4, 0));
        // Turned 90 degrees clockwise, the board's top-left corner is the screen's top right.
        assert_eq!(GunAim { x: AIM_ONE, y: 0 }.native(RotationAngle::Deg90Cw), (0, 0));
        assert_eq!(GunAim { x: 0, y: 0 }.native(RotationAngle::Deg270Cw), (AIM_ONE, 0));
        assert_eq!(aim.native(RotationAngle::Deg180), (AIM_ONE * 3 / 4, AIM_ONE));
    }

    #[test]
    fn scaling_maps_the_edges_and_the_centre_exactly() {
        let at = |x| GunInput { x, ..GunInput::default() };
        assert_eq!(at(0).scale_x(0x136, 0x36A), 0x136);
        assert_eq!(at(AIM_ONE).scale_x(0x136, 0x36A), 0x36A);
        assert_eq!(at(AIM_ONE / 2).scale_x(0x136, 0x36A), 0x250);
        assert_eq!(at(0).scale_x(255, 0), 255);
        assert_eq!(at(AIM_ONE).scale_x(255, 0), 0);
        assert_eq!(at(AIM_ONE).pixel_x(320), 319);
        assert_eq!(at(AIM_ONE / 2).pixel_x(320), 160);
    }

    #[test]
    fn buttons_follow_the_gamepad_rule() {
        let g = GunInput::buttons((0, 0), ArcadePad(0), [0, 200], None);
        assert!(g.fire && !g.second && !g.off_screen);
        let g = GunInput::buttons((0, 0), ArcadePad(ArcadePad::BTN2), [0, 0], Some((true, false)));
        assert!(g.fire && g.second);
        let g = GunInput::buttons((0, 0), ArcadePad(ArcadePad::BTN3), [0, 0], None);
        assert!(g.off_screen && g.trigger(false) && !g.fire);
        let g = GunInput::buttons((0, 0), ArcadePad(0), [255, 0], None);
        assert!(g.shoots_off_screen(true) && !g.shoots_off_screen(false));
    }

    #[test]
    fn the_saved_layout_of_an_aim_is_two_words() {
        let mut probe = StateIo::probe();
        let mut aim = GunAim::CENTRE;
        aim.state(&mut probe);
        assert_eq!(probe.shape(), "4,4,");
        aim = GunAim { x: 123, y: 4567 };
        let mut io = StateIo::save();
        aim.state(&mut io);
        let mut back = GunAim::CENTRE;
        back.state(&mut StateIo::load(io.into_bytes()));
        assert_eq!(back, aim);
    }

    #[test]
    fn the_sight_is_drawn_in_the_players_colour_and_clipped() {
        let (w, h) = (64u32, 48u32);
        let mut fb = vec![0x80u8; (w * h * 4) as usize];
        draw_sight(&mut fb, w, h, 10, 20, 1);
        let px = |fb: &[u8], x: u32, y: u32| {
            let i = ((y * w + x) * 4) as usize;
            [fb[i], fb[i + 1], fb[i + 2]]
        };
        assert_eq!(px(&fb, 10, 20), [255; 3]);
        assert_eq!(px(&fb, 14, 20), SIGHT_COLOURS[1]);
        assert_eq!(px(&fb, 11, 20), [0, 0, 0]);
        assert_eq!(px(&fb, 40, 40), [0x80; 3]);
        draw_sight(&mut fb, w, h, 0, 0, 0);
        draw_sight(&mut fb, w, h, 63, 47, 3);
        assert_eq!(px(&fb, 63, 44), SIGHT_COLOURS[3]);
    }

    #[test]
    fn the_dead_zone_and_the_edge_band_follow_their_settings() {
        let tuned = |dead_zone_pct, edge_pct, axes: [i16; 4]| {
            let mut aim = GunAim::CENTRE;
            let moved = aim.follow_stick(axes, StickTuning { dead_zone_pct, edge_pct });
            (moved, aim.x())
        };
        assert!(tuned(0, 4, [500, 0, 0, 0]).0);
        assert!(!tuned(20, 4, [6_000, 0, 0, 0]).0);
        // With a 15% edge band, 85% of travel already reaches the edge; with none it does not.
        assert_eq!(tuned(6, 15, [27_900, 0, 0, 0]).1, AIM_ONE);
        assert!(tuned(6, 0, [27_900, 0, 0, 0]).1 < AIM_ONE);
    }
}
