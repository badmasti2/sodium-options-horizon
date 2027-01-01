use std::cell::RefCell;

pub const FORWARD: usize = 0;
pub const BACK: usize = 1;
pub const LEFT: usize = 2;
pub const RIGHT: usize = 3;
pub const UP: usize = 4;
pub const DOWN: usize = 5;
pub const SPRINT: usize = 6;
pub const DEFAULT_SPEED: f64 = 1.0;
pub const MIN_SPEED: f64 = 0.05;
pub const MAX_SPEED: f64 = 8.0;
const WHEEL_STEP: f64 = 1.2;
const SPRINT_FACTOR: f64 = 1.5;
const TURN: f64 = 0.15;
const MAX_PITCH: f32 = 90.0;
const RADIUS: f64 = 0.2;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Settings {
    pub noclip: bool,
    pub speed: f64,
    pub vertical: f64,
}

impl Settings {
    pub fn new(noclip: bool, speed: f64, vertical: f64) -> Self {
        let bound = |v: f64| {
            if v.is_finite() {
                v.clamp(MIN_SPEED, MAX_SPEED)
            } else {
                DEFAULT_SPEED
            }
        };
        Self {
            noclip,
            speed: bound(speed),
            vertical: bound(vertical),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Camera {
    pub at: [f64; 3],
    pub previous: [f64; 3],
    pub yaw: f32,
    pub pitch: f32,
    pub view: u8,
}

#[derive(Default)]
struct State {
    settings: Option<Settings>,
    camera: Option<Camera>,
    held: [bool; 7],
    health: Option<f32>,
}

thread_local! {
    static STATE: RefCell<State> = RefCell::new(State::default());
}

pub fn set_settings(settings: Settings) {
    STATE.with_borrow_mut(|s| s.settings = Some(settings));
}

pub fn active() -> bool {
    STATE.with_borrow(|s| s.camera.is_some())
}

pub fn start(eye: [f64; 3], yaw: f32, pitch: f32, view: u8) {
    STATE.with_borrow_mut(|s| {
        s.camera = Some(Camera {
            at: eye,
            previous: eye,
            yaw,
            pitch,
            view,
        });
        s.held = [false; 7];
        s.health = None;
    });
}

pub fn stop() -> Option<u8> {
    STATE.with_borrow_mut(|s| s.camera.take().map(|c| c.view))
}

pub fn inputs(held: [bool; 7]) {
    STATE.with_borrow_mut(|s| s.held = held);
}

// A vanilla health decrease, not armor absorption or the hurt-screen timer.
pub fn damaged(health: Option<f32>) -> bool {
    STATE.with_borrow_mut(|s| {
        let Some(next) = health.filter(|n| n.is_finite()) else {
            return false;
        };
        s.health.replace(next).is_some_and(|old| next < old)
    })
}

pub fn turn(xo: f64, yo: f64) -> bool {
    STATE.with_borrow_mut(|s| {
        let Some(c) = s.camera.as_mut() else {
            return false;
        };
        c.yaw += (xo * TURN) as f32;
        c.pitch = (c.pitch + (yo * TURN) as f32).clamp(-MAX_PITCH, MAX_PITCH);
        true
    })
}

pub fn tick(solid: impl Fn([i32; 3]) -> bool) {
    STATE.with_borrow_mut(|s| {
        let Some(settings) = s.settings else {
            return;
        };
        let held = s.held;
        let Some(c) = s.camera.as_mut() else { return };
        c.previous = c.at;
        let delta = motion(c.yaw, held, settings.speed, settings.vertical);
        c.at = if settings.noclip {
            std::array::from_fn(|i| c.at[i] + delta[i])
        } else {
            slide(c.at, delta, &solid)
        };
    });
}

pub fn view(partial: f32) -> Option<([f64; 3], f32, f32)> {
    STATE.with_borrow(|s| {
        let c = s.camera?;
        let t = f64::from(partial);
        Some((
            std::array::from_fn(|i| c.previous[i] + (c.at[i] - c.previous[i]) * t),
            c.yaw,
            c.pitch,
        ))
    })
}

pub fn wheel(steps: f32) -> Option<Settings> {
    STATE.with_borrow_mut(|s| {
        s.camera?;
        let settings = s.settings.get_or_insert(Settings {
            noclip: true,
            speed: DEFAULT_SPEED,
            vertical: DEFAULT_SPEED,
        });
        settings.speed =
            (settings.speed * WHEEL_STEP.powf(f64::from(steps))).clamp(MIN_SPEED, MAX_SPEED);
        Some(*settings)
    })
}

pub fn motion(yaw: f32, held: [bool; 7], speed: f64, vertical: f64) -> [f64; 3] {
    let axis = |plus: usize, minus: usize| {
        f64::from(u8::from(held[plus])) - f64::from(u8::from(held[minus]))
    };
    let (forward, strafe, rise) = (axis(FORWARD, BACK), axis(LEFT, RIGHT), axis(UP, DOWN));
    let speed = if held[SPRINT] {
        speed * SPRINT_FACTOR
    } else {
        speed
    };
    let yaw = f64::from(yaw).to_radians();
    let (x, z) = (
        strafe * yaw.cos() - forward * yaw.sin(),
        forward * yaw.cos() + strafe * yaw.sin(),
    );
    let length = x.hypot(z);
    let scale = if length > 0.0 { speed / length } else { 0.0 };
    [x * scale, rise * vertical, z * scale]
}

pub fn slide(at: [f64; 3], delta: [f64; 3], solid: &impl Fn([i32; 3]) -> bool) -> [f64; 3] {
    let mut next = at;
    // Test the full path so a fast camera cannot skip a one-block wall.
    let steps = delta.iter().map(|v| v.abs()).fold(0., f64::max).ceil() as usize;
    for _ in 0..steps {
        for axis in 0..3 {
            if delta[axis] == 0. {
                continue;
            }
            let mut moved = next;
            moved[axis] += delta[axis] / steps as f64;
            if !blocked(moved, solid) {
                next = moved;
            }
        }
    }
    next
}

fn blocked(at: [f64; 3], solid: &impl Fn([i32; 3]) -> bool) -> bool {
    let low = at.map(|v| (v - RADIUS).floor() as i32);
    let high = at.map(|v| (v + RADIUS).floor() as i32);
    (low[0]..=high[0])
        .any(|x| (low[1]..=high[1]).any(|y| (low[2]..=high[2]).any(|z| solid([x, y, z]))))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn held(inputs: &[usize]) -> [bool; 7] {
        std::array::from_fn(|i| inputs.contains(&i))
    }

    fn close(a: [f64; 3], b: [f64; 3]) -> bool {
        (0..3).all(|i| (a[i] - b[i]).abs() < 1e-9)
    }

    #[test]
    fn settings_clamp_the_speed_and_refuse_non_numbers() {
        assert_eq!(
            Settings::new(false, 99.0, 1.0),
            Settings {
                noclip: false,
                speed: MAX_SPEED,
                vertical: 1.0,
            }
        );
        assert_eq!(Settings::new(true, 0.0, 1.0).speed, MIN_SPEED);
        assert_eq!(Settings::new(true, f64::NAN, 1.0).speed, DEFAULT_SPEED);
        assert_eq!(Settings::new(true, 1.5, 1.0).speed, 1.5);
    }

    #[test]
    fn moves_like_the_player_faces() {
        assert!(close(
            motion(0.0, held(&[FORWARD]), 1.0, 1.0),
            [0.0, 0.0, 1.0]
        ));
        assert!(close(
            motion(90.0, held(&[FORWARD]), 1.0, 1.0),
            [-1.0, 0.0, 0.0]
        ));
        assert!(close(motion(0.0, held(&[LEFT]), 1.0, 1.0), [1.0, 0.0, 0.0]));
        assert!(close(
            motion(0.0, held(&[UP, SPRINT]), 0.5, 1.0),
            [0.0, 1.0, 0.0]
        ));
        assert!(close(
            motion(0.0, held(&[UP, FORWARD, SPRINT]), 1.0, 0.25),
            [0., 0.25, 1.5]
        ));
        let diagonal = motion(0.0, held(&[FORWARD, LEFT]), 1.0, 1.0);
        assert!((diagonal[0].hypot(diagonal[2]) - 1.0).abs() < 1e-9);
        assert!(close(
            motion(0.0, held(&[FORWARD, BACK]), 1.0, 1.0),
            [0.0; 3]
        ));
    }

    #[test]
    fn slides_along_walls_and_through_air() {
        let wall = |p: [i32; 3]| p[0] == 1;
        assert!(slide([0.5, 0.5, 0.5], [8.0, 0.0, 0.], &wall)[0] < 1.);
        assert!(close(
            slide([0.5, 0.5, 0.5], [0.6, 0.0, 0.4], &wall),
            [0.5, 0.5, 0.9]
        ));
        assert!(close(
            slide([0.5, 0.5, 0.5], [0.6, 0.0, 0.4], &|_| false),
            [1.1, 0.5, 0.9]
        ));
    }

    #[test]
    fn camera_lifecycle_turns_without_the_player_and_interpolates() {
        assert!(!turn(10.0, 10.0));
        assert_eq!(view(0.5), None);
        start([0.0, 64.0, 0.0], 30.0, 10.0, 2);
        assert!(active());
        assert!(turn(100.0, 1000.0));
        let (_, yaw, pitch) = view(0.0).unwrap();
        assert_eq!((yaw, pitch), (45.0, 90.0));
        set_settings(Settings {
            noclip: true,
            speed: 1.0,
            vertical: 1.0,
        });
        assert!(!damaged(Some(15.)));
        assert!(!damaged(Some(17.)));
        assert!(!damaged(None));
        assert!(damaged(Some(16.)));
        inputs(held(&[UP]));
        tick(|_| false);
        assert!(close(view(0.5).unwrap().0, [0.0, 64.5, 0.0]));
        assert!(close(view(1.0).unwrap().0, [0.0, 65.0, 0.0]));
        assert_eq!(wheel(1.0).map(|s| s.speed), Some(1.2));
        assert_eq!(wheel(100.0).map(|s| s.speed), Some(MAX_SPEED));
        assert_eq!(stop(), Some(2));
        assert!(!active());
        assert_eq!(wheel(1.0), None);
    }
}
