//! Status Effect Bars places the filled segment and empty track on a common axis.
use crate::features::{enabled, number};

#[derive(Clone, Copy)]
struct Axis {
    direction: i32,
    padding: i32,
    along: i32,
    across: i32,
    reverse: bool,
    end: bool,
    thickness: i32,
    width: i32,
}

pub fn bars(inventory: bool, size: [i32; 2], fraction: f32) -> [[i32; 4]; 2] {
    let setting = |hud, panel| number(if inventory { panel } else { hud });
    Axis {
        direction: setting("bar_hud_dir", "bar_inv_dir"),
        padding: setting("bar_hud_pad", "bar_inv_pad"),
        along: setting("bar_hud_along", "bar_inv_along"),
        across: setting("bar_hud_across", "bar_inv_across"),
        reverse: enabled("bar_reverse"),
        end: enabled("bar_bottom"),
        thickness: number("bar_height"),
        width: number("bar_width"),
    }
    .rectangles(size, fraction)
}

impl Axis {
    fn rectangles(self, [w, h]: [i32; 2], fraction: f32) -> [[i32; 4]; 2] {
        let vertical = self.direction >= 2;
        let (length, depth) = if vertical { (h, w) } else { (w, h) };
        let extent = ((length - 2 * self.padding).max(0) * self.width + 50) / 100;
        let filled = (fraction.clamp(0., 1.) * extent as f32).round() as i32;
        let thickness = self.thickness.min(depth);
        let main = (length - extent) / 2 + self.along;
        let cross = if self.end {
            depth - self.across - thickness
        } else {
            self.across
        };
        let backwards = self.reverse ^ matches!(self.direction, 1 | 2);
        let rect = |start, n| {
            let pos = main + if backwards { extent - start - n } else { start };
            if vertical {
                [cross, pos, thickness, n]
            } else {
                [pos, cross, n, thickness]
            }
        };
        [rect(0, filled), rect(filled, extent - filled)]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn wide_and_compact_effects_fit_their_own_rows() {
        let mut a = Axis {
            direction: 0,
            padding: 4,
            along: 0,
            across: 3,
            reverse: false,
            end: true,
            thickness: 1,
            width: 100,
        };
        assert_eq!(
            a.rectangles([108, 26], 0.25),
            [[4, 22, 25, 1], [29, 22, 75, 1]]
        );
        a.direction = 1;
        assert_eq!(a.rectangles([32, 32], 0.75)[0], [10, 28, 18, 1]);
        a.direction = 2;
        assert_eq!(
            a.rectangles([32, 32], 0.25),
            [[28, 22, 1, 6], [28, 4, 1, 18]]
        );
        a.direction = 3;
        a.along = 1;
        a.end = false;
        assert_eq!(a.rectangles([32, 32], 0.25)[0], [3, 5, 1, 6]);
        assert_eq!(a.rectangles([32, 6], 2.)[0][3], 0);
    }
}
