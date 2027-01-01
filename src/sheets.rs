//! Java Fusion splits a sheet before handing the resulting sprites to the atlas.
//! Preserve the order of frames and tiles when transposing to Horizon strips.

pub struct Grid {
    pub width: u32,
    pub height: u32,
    pub frames: u32,
    image: u32,
    columns: u32,
    rows: u32,
    across: u32,
    per_tile: bool,
}

impl Grid {
    pub fn new(
        (w, h): (u32, u32),
        (cols, rows): (u32, u32),
        animation: Option<(Option<u32>, Option<u32>)>,
        per_tile: bool,
    ) -> Option<Self> {
        if w == 0
            || h == 0
            || w > 4096
            || h > 4096
            || cols == 0
            || rows == 0
            || w % cols != 0
            || h % rows != 0
        {
            return None;
        }
        let mut width = w / cols;
        let mut height = h / rows;
        if let Some((fw, fh)) = animation {
            if fw.is_none() && fh.is_none() {
                width = width.min(height);
                height = width;
            } else {
                if let Some(n) = fw {
                    if n % cols != 0 {
                        return None;
                    }
                    width = n / cols;
                }
                if let Some(n) = fh {
                    if n % rows != 0 {
                        return None;
                    }
                    height = n / rows;
                }
            }
        }
        if width == 0
            || height == 0
            || width != height
            || (w / cols) % width != 0
            || (h / rows) % height != 0
        {
            return None;
        }
        let across = w / cols / width;
        let frames = across * (h / rows / height);
        if frames > 4096 || height * frames > 65536 {
            return None;
        }
        Some(Self {
            width,
            height,
            frames,
            image: w,
            columns: cols,
            rows,
            across,
            per_tile,
        })
    }

    /// Pixel offset of one row, for a validated tile and local frame number.
    pub fn row(&self, tile: u32, frame: u32, y: u32) -> usize {
        let (tx, ty) = (tile % self.columns, tile / self.columns);
        let (fx, fy) = (frame % self.across, frame / self.across);
        let (x, y0) = if self.per_tile {
            (tx * self.across + fx, ty * (self.frames / self.across) + fy)
        } else {
            (fx * self.columns + tx, fy * self.rows + ty)
        };
        (((y0 * self.height + y) * self.image + x * self.width) * 4) as usize
    }
}

/// Continuity accepts comma separators and inclusive positive weight ranges.
/// Never expand more entries than a native CTM rule can consume.
pub fn weights(value: &str) -> String {
    value
        .split([',', ' ', '\t'])
        .filter(|s| !s.is_empty())
        .flat_map(|v| {
            let (a, b) = v.split_once('-').unwrap_or((v, v));
            let (a, b) = (a.parse::<i32>().unwrap_or(0), b.parse::<i32>().unwrap_or(0));
            a.max(1)..=if a > 0 { b } else { 0 }
        })
        .take(4096)
        .map(|n| n.to_string())
        .collect::<Vec<_>>()
        .join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn framed_and_per_tile_random_sheets_address_different_rows() {
        let meta = (None, None);
        let grid = |per_tile| Grid::new((32, 64), (2, 2), Some(meta), per_tile).unwrap();
        let (a, b) = (grid(false), grid(true));
        assert_eq!((a.width, a.height, a.frames), (16, 16, 2));
        assert_eq!(a.row(1, 1, 0), 4 * (32 * 32 + 16));
        assert_eq!(b.row(1, 1, 0), 4 * (16 * 32 + 16));
        assert_eq!(a.row(3, 1, 15), 4 * (63 * 32 + 16));
        assert_eq!(b.row(3, 1, 15), 4 * (63 * 32 + 16));
    }
    #[test]
    fn explicit_width_horizontal_frames_and_broken_dimensions() {
        let meta = (Some(32), Some(16));
        let grid = Grid::new((64, 16), (2, 1), Some(meta), false).unwrap();
        assert_eq!(grid.row(1, 1, 0), 48 * 4);
        assert!(Grid::new((63, 16), (2, 1), Some(meta), false).is_none());
        assert!(Grid::new((32, 16), (2, 1), Some((Some(0), None)), false).is_none());
        assert!(Grid::new((32, 16), (0, 1), None, false).is_none());
    }
    #[test]
    fn ranges_are_bounded_and_blockstate_lists_remain_separate() {
        assert_eq!(weights("3-5,1,7 0"), "3 4 5 1 7");
        assert_eq!(weights("1-2147483647").split_whitespace().count(), 4096);
    }
}
