//! The G80's vector generator: symbols placed by a list in vector RAM, each a list of lines by angle
//! and length, turned and scaled as a whole.
//!
//! Ported from MAME 0.289's `src/mame/sega/segag80v_v.cpp` (`BSD-3-Clause`, Aaron Giles). A line is
//! worked out from its length at once; the counters are stepped only where a line can leave the
//! picture.

use cab_board::beam::Stroke;

/// Clocks of the generator (15.46848 MHz / 6) between two interrupts, which end a list that has
/// not ended by itself.
const FRAME: i32 = 0x1F788 / 2;
/// Clocks in a step of its sequence.
const STEP: i32 = 16;
/// Units down the screen that the monitor does not show.
const TOP: i32 = 96;
/// Units down that it shows.
pub const HIGH: i32 = 833;
/// Units across.
pub const WIDE: i32 = 1025;

/// A position on the screen, and whether the DAC circuit holds it at the edge with the beam off.
fn place(x: u16, y: u16) -> ((i32, i32), bool) {
    let axis = |v: u16| {
        let v = i32::from(v & 0x7FF) ^ 0x200;
        match v & 0x600 {
            0x200 => (0, true),
            0x400 => (0x3FF, true),
            _ => (v & 0x3FF, false),
        }
    };
    let ((x, off), (y, far)) = (axis(x), axis(y));
    // Up the screen is up in the counters.
    (((x) << 16, (HIGH - (y - TOP)) << 16), off | far)
}

/// The colour of a line's attribute byte, two bits a gun.
fn colour(attribute: u8) -> [u8; 3] {
    let gun = |shift: u8| (attribute >> shift & 3) * 0x55;
    [gun(5), gun(3), gun(1)]
}

/// Draws the list in `ram` into `out` (emptied first), from `sines`, the PROM at U39. Gives the
/// generator's clocks until it is done.
pub fn draw(ram: &[u8; 0x1000], sines: &[u8], out: &mut Vec<Stroke>) -> i32 {
    out.clear();
    let sine = |angle: u16| {
        let v = u32::from(sines[usize::from(angle & 0x1FF) << 1]);
        v + (v >> 7)
    };
    let byte = |at: u16| ram[usize::from(at & 0xFFF)];
    let word = |at: u16, high: u8| u16::from(byte(at)) | u16::from(byte(at + 1) & high) << 8;
    let mut left = FRAME;
    let mut symbol = 0u16;
    while left > 0 {
        let draw = byte(symbol);
        // Bit 2 of a position's high byte goes into both of the counter's top bits.
        let position = |at: u16| {
            let v = word(at, 7);
            v | (v << 1) & 0x800
        };
        let (mut x, mut y) = (position(symbol + 1), position(symbol + 3));
        let mut line = word(symbol + 5, 0x0F);
        let turn = word(symbol + 7, 3);
        let scale = u32::from(byte(symbol + 9));
        symbol = symbol.wrapping_add(10);
        left -= 10 * STEP;
        if draw & 1 != 0 {
            let (mut beam, _) = place(x, y);
            while left > 0 {
                let attribute = byte(line);
                let length = ((u32::from(byte(line + 1)) * scale) >> 7) as i32;
                let angle = word(line + 2, 3).wrapping_add(turn);
                line = (line + 4) & 0xFFF;
                left -= 4 * STEP;
                let (dx, dy) = (sine(angle), sine(angle + 0x100));
                let (back, down) = (angle & 0x200 != 0, (angle + 0x100) & 0x200 != 0);
                let rgb = colour(attribute);
                let lit = attribute & 1 != 0 && rgb != [0; 3];
                let mut to = |from: (i32, i32), to: (i32, i32)| {
                    if lit {
                        out.push(Stroke { from, to, rgb, level: 255, dwell: 0 });
                    }
                    to
                };
                let after = |steps: i32| {
                    let moved = |d: u32, back: bool| {
                        let by = ((steps as u32 * d) >> 8) as u16;
                        if back { by.wrapping_neg() } else { by }
                    };
                    (x.wrapping_add(moved(dx, back)), y.wrapping_add(moved(dy, down)))
                };
                let steps = length.min(left.max(0));
                let (end_x, end_y) = after(steps);
                let ((_, was_off), (end, is_off)) = (place(x, y), place(end_x, end_y));
                if !was_off && !is_off {
                    beam = to(beam, end);
                } else if steps > 0 {
                    let mut off = was_off;
                    for n in 1..=steps {
                        let (x, y) = after(n);
                        let (at, now) = place(x, y);
                        if now != off {
                            beam = if now { to(beam, at) } else { at };
                        }
                        off = now;
                    }
                    if !off {
                        beam = to(beam, end);
                    }
                }
                (x, y) = (end_x, end_y);
                left -= steps;
                if attribute & 0x80 != 0 {
                    break;
                }
            }
        }
        if draw & 0x80 != 0 {
            break;
        }
    }
    FRAME - left
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A list of one symbol at `x`, `y` with one line.
    fn list(x: u16, y: u16, line: [u8; 4]) -> Box<[u8; 0x1000]> {
        let mut ram = Box::new([0; 0x1000]);
        let [xl, xh] = x.to_le_bytes();
        let [yl, yh] = y.to_le_bytes();
        ram[..10].copy_from_slice(&[0x81, xl, xh, yl, yh, 0x00, 0x01, 0, 0, 0x80]);
        ram[0x100..0x104].copy_from_slice(&line);
        ram
    }

    /// A PROM whose first quarter is 0 and whose second is full.
    fn sines() -> Vec<u8> {
        (0..0x400).map(|i| if i < 0x200 { 0 } else { 0xFF }).collect()
    }

    #[test]
    fn a_line_goes_as_far_as_its_length_in_its_colour() {
        let mut out = Vec::new();
        let clocks = draw(&list(0x400, 0x400, [0x80 | 0x61, 100, 0, 0]), &sines(), &mut out);
        assert_eq!(clocks, 14 * STEP + 100);
        assert_eq!(out.len(), 1);
        assert_eq!(out[0].rgb, [255, 0, 0]);
        assert_eq!(out[0].from, (0x200 << 16, (HIGH - 0x200 + TOP) << 16));
        assert_eq!(out[0].to, (0x200 << 16, (HIGH - 0x200 + TOP - 100) << 16));
    }

    #[test]
    fn a_line_is_lit_only_on_the_screen() {
        let mut out = Vec::new();
        // From below the edge up into the picture.
        draw(&list(0x400, 0x1F0, [0x80 | 0x7F, 100, 0, 0]), &sines(), &mut out);
        assert_eq!(out.len(), 1);
        assert_eq!((out[0].from.1, out[0].to.1), ((HIGH + TOP) << 16, (HIGH + TOP - 84) << 16));
        // Beside it nothing is seen.
        draw(&list(0x100, 0x400, [0x80 | 0x7F, 100, 0, 0]), &sines(), &mut out);
        assert!(out.is_empty());
    }

    #[test]
    fn a_list_without_an_end_is_cut_by_the_next_interrupt() {
        let mut out = Vec::new();
        assert!(draw(&[0; 0x1000], &sines(), &mut out) >= FRAME);
    }
}
