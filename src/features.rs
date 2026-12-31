//! Active settings shared by the mod API and the native rendering helpers.
use std::sync::atomic::{AtomicBool, AtomicI32, Ordering};

pub const KEYS: &[&str] = &[
    "scroll",
    "swapping",
    "message_motion",
    "message_fade",
    "input_motion",
    "hide_indicator",
    "chat_heads",
    "more_chat_history",
    "head_shadow",
    "ease",
    "ease_logo",
    "ease_lists",
    "ease_containers",
    "eating",
    "background_reload",
    "progress",
    "previews",
    "colored_boxes",
    "visuality",
    "slime",
    "charge",
    "sparkle",
    "soul",
    "circles",
    "hit_particles",
    "shiny_armor",
    "shiny_blocks",
    "smooth_hotbar",
    "confirm_reset_keys",
    "bar_hud",
    "bar_inventory",
    "bar_color",
    "bar_bottom",
    "bar_beacons",
    "inv_move",
    "inv_creative",
    "inv_jump",
    "inv_sprint",
    "inv_background",
    "mouse_wheel",
    "mouse_place",
    "mouse_collect",
    "mouse_shift",
    "cherished",
    "world_trash",
    "simple_packs",
    "download_packs",
    "fast_quit",
    "better_f3",
    "debug_shadow",
    "debug_sides",
    "fancy_toasts",
    "toast_animation",
    "toast_transparent",
    "toast_sound",
    "better_stats",
    "stat_models",
    "better_advancements",
    "adv_fade",
    "adv_title",
    "soul_fire",
    "soul_visual",
    "soul_damage",
    "soul_spread",
    "soul_enchantments",
    "dynamic_self",
    "dynamic_entities",
    "dynamic_water",
];
// Key, lower bound, upper bound, step, default.
pub const RANGES: &[(&str, i32, i32, i32, i32)] = &[
    ("dynamic_tnt", 0, 2, 1, 1),
    ("dynamic_creeper", 0, 2, 1, 0),
    ("adv_size", 50, 100, 5, 100),
    ("adv_zoom", 50, 200, 10, 100),
    ("adv_details", 0, 2, 1, 0),
    ("adv_order", 0, 1, 1, 0),
    ("adv_lines", 0, 2, 1, 0),
    ("adv_tint", 0, 3, 1, 0),
    ("debug_colors", 0, 4, 1, 0),
    ("debug_gap", 0, 12, 1, 5),
    ("debug_opacity", 0, 100, 5, 55),
    ("debug_margin", 0, 16, 1, 2),
    ("toast_skin", 0, 7, 1, 0),
    ("toast_motion", 0, 3, 1, 0),
    ("toast_anchor", 0, 3, 1, 0),
    ("toast_speed", 50, 200, 10, 100),
];
static LEVELS: [AtomicI32; RANGES.len()] = [const { AtomicI32::new(-1) }; RANGES.len()];
pub fn set_number(key: &str, value: i32) {
    if let Some(i) = RANGES.iter().position(|r| r.0 == key) {
        LEVELS[i].store(value.clamp(RANGES[i].1, RANGES[i].2), Ordering::Relaxed);
    }
}
pub fn number(key: &str) -> i32 {
    let Some(i) = RANGES.iter().position(|r| r.0 == key) else {
        return 0;
    };
    match LEVELS[i].load(Ordering::Relaxed) {
        -1 => RANGES[i].4,
        n => n,
    }
}

static FLAGS: [AtomicBool; KEYS.len()] = [const { AtomicBool::new(true) }; KEYS.len()];

static REDUCED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
pub fn enabled(key: &str) -> bool {
    if REDUCED.load(Ordering::Relaxed)
        && matches!(
            key,
            "scroll"
                | "toast_animation"
                | "smooth_hotbar"
                | "swapping"
                | "ease"
                | "input_motion"
                | "message_motion"
                | "message_fade"
        )
    {
        return false;
    }
    KEYS.iter()
        .position(|&k| k == key)
        .is_some_and(|i| FLAGS[i].load(Ordering::Relaxed))
}
/// SmoothGUI 2.1.2 moves only the outline. Keep fractional progress until drawing.
pub fn hotbar_step(current: f32, target: f32, dt: f32) -> f32 {
    let delta = target - current;
    if delta.abs() < 1. {
        target
    } else {
        current + delta * (dt.clamp(0., 0.1) * 35.).min(1.)
    }
}
pub fn sender(line: &str) -> Option<(usize, &str)> {
    let mut text = line.trim_start();
    while text.starts_with('[') {
        text = text.split_once(']')?.1.trim_start();
    }
    let name = if let Some(t) = text.strip_prefix('<') {
        t.split_once('>')?.0.trim_start_matches('~')
    } else if let Some((n, _)) = text.split_once(": ") {
        n
    } else {
        text.split_once(' ')?.0
    };
    if name.is_empty()
        || name.len() > 16
        || !name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
    {
        return None;
    }
    if !text.starts_with('<')
        && !text.starts_with(&format!("{name}: "))
        && ![
            " joined the game",
            " left the game",
            " whispers to you: ",
            " was slain by ",
            " was killed by ",
            " has made the advancement ",
        ]
        .iter()
        .any(|s| text[name.len()..].starts_with(s))
    {
        return None;
    }
    Some((line.len() - text.len() + text.find(name)?, name))
}
pub fn update(key: &str, on: bool) {
    if key == "reduced" {
        REDUCED.store(on, Ordering::Relaxed);
        return;
    }
    if let Some(i) = KEYS.iter().position(|&k| k == key) {
        FLAGS[i].store(on, Ordering::Relaxed);
    }
}

#[derive(Clone, Copy, Default)]
pub struct ScrollMotion {
    velocity: f64,
    ticks: f64,
    last: Option<std::time::Instant>,
}
impl ScrollMotion {
    pub fn wheel(&mut self, distance: f64) {
        if !distance.is_finite() || distance == 0.0 {
            return;
        }
        let mut impulse = distance.clamp(-10.0, 10.0) * 0.5;
        if self.velocity == 0.0 || impulse.signum() != self.velocity.signum() {
            impulse *= 2.5;
        }
        self.velocity = self.velocity * 0.975f64.powf(5.0 * self.ticks) + impulse;
        self.ticks = 0.;
        self.last.get_or_insert_with(std::time::Instant::now);
    }
    fn elapsed(&mut self) -> f64 {
        let Some(last) = self.last else { return 0. };
        let now = std::time::Instant::now();
        self.last = Some(now);
        now.duration_since(last).as_secs_f64().min(0.1) * 20.
    }
    pub fn step(&mut self, pos: f64, limit: f64) -> f64 {
        if self.last.is_none() {
            return pos.clamp(0., limit);
        }
        let dt = self.elapsed();
        self.advance(pos, limit, dt)
    }
    pub fn next_delta(&mut self) -> Option<f64> {
        let dt = self.elapsed();
        let distance = self.distance(dt);
        if distance.is_none() {
            *self = Self::default();
        }
        distance
    }
    fn distance(&mut self, dt: f64) -> Option<f64> {
        let speed = self.velocity * 0.975f64.powf(self.ticks * 10.);
        if speed.abs() < 1.0 {
            return None;
        }
        let k = -10. * 0.975f64.ln();
        let t = dt.min(speed.abs().ln() / k);
        self.ticks += dt;
        Some(speed * (1. - (-k * t).exp()) / k)
    }
    fn advance(&mut self, mut pos: f64, limit: f64, dt: f64) -> f64 {
        let bound = pos.clamp(0., limit);
        if bound != pos {
            let excess = pos - bound;
            let after = ((excess.abs() + 4.) * (-dt / 0.96).exp() - 4.).max(0.);
            pos = bound
                + if after < 0.2 {
                    0.
                } else {
                    excess.signum() * after
                };
        }
        if let Some(distance) = self.distance(dt) {
            pos += distance;
            if pos < 0. || pos > limit {
                self.velocity = 0.;
            }
        } else if pos >= 0. && pos <= limit {
            *self = Self::default();
        }
        pos
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sender_preserves_prefixes_and_only_accepts_player_names() {
        for (line, name) in [
            ("<Alex> hello", "Alex"),
            ("<Scout_3> hello", "Scout_3"),
            ("[19:42] [VIP] <Scout_3> hello", "Scout_3"),
            (" [✦] [VIP] <~Test_2> hi", "Test_2"),
            ("Sam joined the game", "Sam"),
            ("Jack99: <Bob> hi", "Jack99"),
        ] {
            let (start, parsed) = sender(line).unwrap();
            assert_eq!(parsed, name);
            assert!(line[start..].starts_with(name));
        }
        for line in [
            "<> hi",
            "<very_long_player_name> hi",
            "a message about <Alex>",
            "[Server] hello",
            "<🤖> hi",
        ] {
            assert_eq!(sender(line), None);
        }
    }
    #[test]
    fn hotbar_follows_java_and_retargets_without_overshoot() {
        let x = hotbar_step(0., 160., 1. / 60.);
        assert_eq!(x.round(), 93.);
        let y = hotbar_step(x, 0., 1. / 60.);
        assert_eq!(y.round(), 39.);
        assert_eq!(hotbar_step(159.2, 160., 0.), 160.);
        assert_eq!(hotbar_step(20., 0., 0.3), 0.);
        assert_eq!(hotbar_step(0., 140., 0.), 0.);
    }
    #[test]
    fn friction_distance_bounce_and_direction() {
        let travel = |fps: u32| {
            let mut s = ScrollMotion::default();
            s.wheel(12.);
            let mut y = 0.;
            for _ in 0..fps {
                y = s.advance(y, 200., 20. / fps as f64);
            }
            y
        };
        assert!((travel(30) - travel(144)).abs() < 0.001);
        assert!((44.0..47.).contains(&travel(60)));
        let mut s = ScrollMotion::default();
        s.wheel(-12.);
        let mut y = s.advance(0., 100., 0.3);
        assert!(y < 0.);
        for _ in 0..10 {
            y = s.advance(y, 100., 0.3);
        }
        assert_eq!(y, 0.);
        s.wheel(10.);
        s.wheel(-10.);
        assert!(s.velocity <= 0.);
        assert_eq!(ScrollMotion::default().next_delta(), None);
        let mut wheel = ScrollMotion::default();
        wheel.wheel(-18.);
        assert!(wheel.distance(0.3).unwrap() < 0.);
        wheel.distance(20.);
        assert_eq!(wheel.next_delta(), None);
    }
}
