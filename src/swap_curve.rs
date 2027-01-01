//! The Java curve stores intermediate points, with duplicate end points.
//! Only the visual item trajectory reads these values. Slot clicks stay native.
use std::sync::RwLock;

pub const SETTING: &str = "swap_curve_points";
pub const MAX: usize = 32;
pub type Point = [f32; 2];
static CURRENT: RwLock<Vec<Point>> = RwLock::new(Vec::new());

fn parse(text: &str) -> Option<Vec<Point>> {
    if text.len() > 1024 {
        return None;
    }
    let points: Vec<Point> = serde_json::from_str(text).ok()?;
    let mut prev = 0.;
    for &[x, y] in &points {
        if !(x > prev && x < 1. && (-0.2..=1.2).contains(&y)) {
            return None;
        }
        prev = x;
    }
    (points.len() <= MAX).then_some(points)
}

pub fn load(text: &str) {
    *CURRENT.write().unwrap_or_else(|e| e.into_inner()) = parse(text).unwrap_or_default();
}

pub fn points() -> Vec<Point> {
    CURRENT.read().unwrap_or_else(|e| e.into_inner()).clone()
}

pub fn progress(t: f32) -> f32 {
    sample(&CURRENT.read().unwrap_or_else(|e| e.into_inner()), t)
}

// Uniform Catmull–Rom with zero tension, as in CatmullRomWidget. Time
// selects the segment by X, then interpolates Y on that segment.
pub fn sample(points: &[Point], t: f32) -> f32 {
    if t <= 0. || t >= 1. {
        return t.clamp(0., 1.);
    }
    let i = points.partition_point(|p| p[0] <= t);
    let point = |n: isize| {
        if n < 0 {
            [0., 0.]
        } else {
            points.get(n as usize).copied().unwrap_or([1., 1.])
        }
    };
    let [a, b, c, d] = [-2, -1, 0, 1].map(|j| point(i as isize + j));
    let u = (t - b[0]) / (c[0] - b[0]);
    let (m1, m2) = ((c[1] - a[1]) * 0.5, (d[1] - b[1]) * 0.5);
    let delta = c[1] - b[1];
    b[1] + u * (m1 + u * (3. * delta - 2. * m1 - m2 + u * (m1 + m2 - 2. * delta)))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn follows_control_points_and_duplicated_endpoints() {
        assert_eq!(sample(&[], 0.25), 0.203125);
        let points = parse("[[0.2,0.9],[0.7,1.12]]").unwrap();
        for [t, y] in [[0., 0.], [0.2, 0.9], [0.7, 1.12], [1., 1.]] {
            assert_eq!(sample(&points, t), y);
        }
        assert_eq!(
            parse(&serde_json::to_string(&points).unwrap()),
            Some(points)
        );
    }
    #[test]
    fn rejects_invalid_and_unsorted_curves() {
        for raw in [
            "[[-1,0]]",
            "[[1,0]]",
            "[[0.5,8]]",
            "[[0.4,0],[0.4,1]]",
            "[[0.7,1],[0.6,0]]",
            "[[]]",
            "NaN",
        ] {
            assert!(parse(raw).is_none());
        }
        let huge: Vec<_> = (1..=MAX + 1).map(|n| [n as f32 / 100., 0.]).collect();
        assert!(parse(&serde_json::to_string(&huge).unwrap()).is_none());
    }
}
