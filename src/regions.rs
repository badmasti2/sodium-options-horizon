//! Combine the independent Animatica clocks that share a single atlas entry.
//! All work takes place during a resource reload.
#[derive(Clone, Debug)]
pub struct Track {
    pub frames: Vec<(usize, u32)>,
    pub blend: bool,
}

#[derive(Clone, Copy, Default, Debug)]
pub struct Sample {
    pub frame: usize,
    pub next: usize,
    pub elapsed: u32,
    pub duration: u32,
}

impl Sample {
    pub fn channel(self, a: u8, b: u8) -> u8 {
        if self.elapsed == 0 {
            return a;
        }
        let t = u64::from(self.elapsed);
        let d = u64::from(self.duration);
        ((u64::from(a) * (d - t) + u64::from(b) * t) / d) as u8
    }
}

fn shared_cycle(a: u64, b: u64) -> Option<u64> {
    let (mut x, mut y) = (a, b);
    while y != 0 {
        (x, y) = (y, x % y);
    }
    (a / x).checked_mul(b)
}

// A source may hold a frame for part of its duration before fading. Two
// adjacent references to that frame let the native atlas perform this delay.
pub fn add_frame(frames: &mut Vec<(usize, u32)>, index: usize, time: u32, skip: u32) {
    let hold = skip.min(time - 1);
    if hold > 0 {
        frames.push((index, hold));
    }
    frames.push((index, time - hold));
}

/// Emit the image at each change and how many ticks to keep it. For synchronized
/// frames, leave interpolation to Horizon. Mixed clocks need intermediate ticks
/// only during a fade, so stationary regions never fade into their next image.
pub fn compose(
    tracks: &[Track],
    limit: usize,
    mut emit: impl FnMut(&[Sample], u32),
) -> Option<bool> {
    let first = tracks.first()?;
    let mut cycle = 1;
    for track in tracks {
        let mut length = 0u64;
        for &(_, time) in &track.frames {
            if time == 0 {
                return None;
            }
            length = length.checked_add(u64::from(time))?;
        }
        if length == 0 {
            return None;
        }
        cycle = shared_cycle(cycle, length)?;
    }
    let native = first.blend
        && tracks.iter().all(|t| {
            t.blend
                && t.frames
                    .iter()
                    .map(|p| p.1)
                    .eq(first.frames.iter().map(|p| p.1))
        });
    let mut active = vec![(0usize, 0u32); tracks.len()];
    let mut samples = vec![Sample::default(); tracks.len()];
    let mut left = cycle;
    for _ in 0..limit {
        let mut step = u32::MAX;
        for ((sample, track), &(i, elapsed)) in samples.iter_mut().zip(tracks).zip(&active) {
            let (frame, duration) = track.frames[i];
            let next = track.frames[(i + 1) % track.frames.len()].0;
            let fade = !native && track.blend && next != frame;
            *sample = Sample {
                frame,
                next,
                elapsed: if fade { elapsed } else { 0 },
                duration,
            };
            step = step.min(if fade { 1 } else { duration - elapsed });
        }
        emit(&samples, step);
        left = left.checked_sub(u64::from(step))?;
        if left == 0 {
            return Some(native);
        }
        for ((idx, time), track) in active.iter_mut().zip(tracks) {
            *time += step;
            if *time == track.frames[*idx].1 {
                *time = 0;
                *idx = (*idx + 1) % track.frames.len();
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn two_regions_keep_their_own_clocks() {
        let a = Track {
            blend: false,
            frames: vec![(0, 2), (1, 2)],
        };
        let b = Track {
            blend: false,
            frames: vec![(3, 3), (4, 3)],
        };
        let mut emitted = Vec::new();
        let tracks = [a, b];
        assert_eq!(
            compose(&tracks, 8, |s, d| emitted.push((s[0].frame, s[1].frame, d))),
            Some(false)
        );
        assert_eq!(
            emitted,
            [
                (0, 3, 2),
                (1, 3, 1),
                (1, 4, 1),
                (0, 4, 2),
                (1, 3, 2),
                (0, 3, 1),
                (0, 4, 1),
                (1, 4, 2)
            ]
        );
        assert_eq!(compose(&tracks, 7, |_, _| {}), None);
    }
    #[test]
    fn delayed_and_mixed_interpolation_stays_local() {
        let mut a = Track {
            blend: true,
            frames: vec![],
        };
        add_frame(&mut a.frames, 0, 4, 2);
        add_frame(&mut a.frames, 1, 4, 2);
        assert_eq!(a.frames, [(0, 2), (0, 2), (1, 2), (1, 2)]);
        assert_eq!(compose(std::slice::from_ref(&a), 4, |_, _| {}), Some(true));
        let b = Track {
            blend: false,
            frames: vec![(2, 4), (3, 4)],
        };
        let mut values = Vec::new();
        assert_eq!(
            compose(&[a, b], 8, |s, d| {
                let colors = [0, 240, 15, 220];
                let value = |v: Sample| v.channel(colors[v.frame], colors[v.next]);
                values.extend(std::iter::repeat_n((value(s[0]), value(s[1])), d as usize));
            }),
            Some(false)
        );
        assert_eq!(
            values,
            [
                (0, 15),
                (0, 15),
                (0, 15),
                (120, 15),
                (240, 220),
                (240, 220),
                (240, 220),
                (120, 220)
            ]
        );
    }
    #[test]
    fn impossible_periods_and_zero_time_are_rejected() {
        let mk = |n| Track {
            blend: false,
            frames: vec![(0, n)],
        };
        assert_eq!(compose(&[mk(0)], 40, |_, _| panic!()), None);
        assert_eq!(
            compose(
                &[mk(u32::MAX), mk(u32::MAX - 1), mk(u32::MAX - 2)],
                40,
                |_, _| panic!()
            ),
            None
        );
    }
}
