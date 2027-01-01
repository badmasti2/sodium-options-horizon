//! Active settings shared by the mod API and the native rendering helpers.
use std::sync::atomic::{AtomicBool, AtomicI32, Ordering};

// A shared registry keeps rendering hooks independent of the number of controls.
macro_rules! switches {
    ($($key:literal => $default:literal,)+) => {
        pub const KEYS: &[(&str, bool)] = &[$(($key, $default)),+];
        fn flag(key: &str) -> Option<&'static AtomicBool> {
            match key {
                $($key => {
                    static STATE: AtomicBool = AtomicBool::new($default);
                    Some(&STATE)
                },)+
                _ => None,
            }
        }
    }
}
switches! {
    "cave_culling" => true,
    "scroll" => true,
    "swapping" => true,
    "world_animations" => true,
    "world_gates" => true,
    "world_doors" => true,
    "world_trapdoors" => true,
    "mount_hud" => true,
    "mount_food" => true,
    "mount_jump" => true,
    "xaero_minimap" => true,
    "mini_coords" => true,
    "mini_radar" => true,
    "mini_waypoints" => true,
    "mini_labels" => true,
    "mini_big" => true,
    "world_map" => true,
    "world_grid" => false,
    "world_coords" => true,
    "world_points" => true,
    "map_save" => true,
    "map_death" => true,
    "emf" => true,
    "emf_legacy" => true,
    "emf_animations" => true,
    "emf_variants" => true,
    "emf_folders" => true,
    "emf_flip" => true,
    "etf" => true,
    "etf_random" => true,
    "etf_blink" => true,
    "etf_emissive" => true,
    "etf_legacy" => true,

    "message_motion" => true,
    "message_fade" => true,
    "input_motion" => true,
    "hide_indicator" => true,
    "chat_heads" => true,
    "more_chat_history" => true,
    "head_shadow" => true,
    "ease" => true,
    "ease_logo" => true,
    "ease_lists" => true,
    "ease_containers" => true,
    "eating" => true,
    "background_reload" => true,
    "progress" => true,
    "previews" => true,
    "colored_boxes" => true,
    "visuality" => true,
    "slime" => true,
    "charge" => true,
    "sparkle" => true,
    "soul" => true,
    "circles" => true,
    "hit_particles" => true,
    "shiny_armor" => true,
    "shiny_blocks" => true,
    "smooth_hotbar" => true,
    "confirm_reset_keys" => true,
    "bar_hud" => true,
    "bar_inventory" => true,
    "bar_color" => true,
    "bar_bottom" => true,
    "bar_beacons" => true,
    "inv_move" => true,
    "inv_creative" => true,
    "inv_jump" => true,
    "inv_sprint" => true,
    "inv_background" => true,
    "mouse_wheel" => true,
    "mouse_place" => true,
    "mouse_collect" => true,
    "mouse_shift" => true,
    "cherished" => true,
    "world_trash" => true,
    "simple_packs" => true,
    "download_packs" => true,
    "fast_quit" => true,
    "better_f3" => true,
    "debug_shadow" => true,
    "debug_sides" => true,
    "fancy_toasts" => true,
    "toast_animation" => true,
    "toast_transparent" => true,
    "toast_sound" => true,
    "better_stats" => true,
    "stat_models" => true,
    "better_advancements" => true,
    "adv_fade" => true,
    "adv_title" => true,
    "soul_fire" => true,
    "soul_visual" => true,
    "soul_damage" => true,
    "soul_spread" => true,
    "soul_enchantments" => true,
    "dynamic_self" => true,
    "dynamic_entities" => true,
    "dynamic_water" => true,
    "sodium" => true,
    "animatica" => true,
    "bbe" => true,
    "continuity" => true,
    "iris" => true,
    "more_culling" => true,
    "sodium_extra" => true,
    "reeses" => true,
    "mod_menu" => true,
    "fusion" => true,
    "smooth_scrolling" => true,
    "chat_animation" => true,
    "effect_bars" => true,
    "mouse_tweaks" => true,
    "mod_badges" => true,
    "mod_desc" => true,
    "mod_icons" => true,
    "mod_search_desc" => false,
    "show_all" => false,
    "hide_menu_hud" => true,
    "debug_auto" => false,
    "debug_spaces" => false,
    "debug_animate" => true,
    "debug_crosshair" => false,
    "debug_sidebar" => true,
    "debug_bossbar" => true,
    "debug_profiler" => false,
    "debug_tps" => false,
    "debug_ping" => false,
    "debug_cache" => true,
    "debug_memory" => true,
    "anim_optifine" => true,
    "anim_mcpatcher" => true,
    "anim_own" => true,
    "anim_regions" => true,
    "ctm_join" => true,
    "ctm_edges" => true,
    "ctm_overlay" => true,
    "ctm_random" => true,
    "ctm_repeat" => true,
    "ctm_fixed" => true,
    "fusion_connect" => true,
    "fusion_overlay" => true,
    "fusion_random" => true,
    "fusion_continuous" => true,
    "fusion_scrolling" => true,
    "fusion_emissive" => true,
    "fusion_tint" => true,
    "grass_grass" => true,
    "grass_path" => true,
    "grass_mycelium" => true,
    "grass_podzol" => true,
    "grass_nylium" => true,
    "grass_snow" => true,
    "skin_sleeve" => true,
    "skin_hat" => true,
    "skin_jacket" => true,
    "skin_left" => true,
    "skin_right" => true,
    "skin_legs_l" => true,
    "skin_legs_r" => true,
    "wheel_bounce" => true,
    "hotbar_wrap" => true,
    "swap_partial" => true,
    "swap_inventory" => true,
    "swap_container" => true,
    "swap_creative" => true,
    "ease_fade" => true,
    "ease_bounce" => true,
    "ease_stagger" => true,
    "head_hat" => true,
    "head_joins" => true,
    "head_awards" => true,
    "head_deaths" => true,
    "head_whisper" => true,
    "food_hunger" => true,
    "food_sat" => true,
    "food_colors" => true,
    "food_above" => false,
    "eat_plants" => true,
    "eat_meat" => true,
    "eat_snacks" => true,
    "eat_stew" => true,
    "eat_drinks" => true,
    "eat_rare" => true,
    "reload_track" => true,
    "box_other" => true,
    "box_lock" => true,
    "box_counts" => true,
    "box_abbrev" => true,
    "box_hover" => true,
    "bar_back" => true,
    "bar_reverse" => false,
    "visual_bright" => true,
    "visual_trails" => true,
    "visual_soil" => true,
    "reset_warning" => false,
    "reset_keyboard" => true,
    "reset_flip" => false,
    "star_worlds" => true,
    "star_servers" => true,
    "star_top" => true,
    "star_hover" => false,
    "star_tips" => true,
    "trash_button" => true,
    "trash_left" => false,
    "trash_report" => false,
    "trash_flip" => false,
    "pack_shared" => true,
    "pack_icons" => true,
    "pack_labels" => false,
    "save_notice" => true,
    "save_back" => true,
    "save_dots" => false,
    "save_timer" => false,
    "inv_forward" => true,
    "inv_strafe" => true,
    "inv_normal" => true,
    "wheel_invert" => false,
    "wheel_shift" => false,
    "wheel_output" => true,
    "wheel_pull" => true,
    "wheel_push" => true,
    "dynamic_item" => true,
    "dynamic_fire" => true,
    "toast_desc" => true,
    "stats_active" => false,
    "stats_group" => false,
    "stats_tips" => true,
    "adv_invert" => false,
    "adv_tips" => true,
    "adv_descriptions" => true,
    "adv_counts" => true,
    "iris_extensions" => true,
    "iris_hint" => true,
    "iris_preview" => true,
    "iris_highlight" => true,
    "soul_first" => true,
    "soul_players" => true,
    "soul_mobs" => true,
    "soul_items" => true,
    "soul_arrows" => true,
    "soul_arrow_transfer" => true,
    "soul_mob_transfer" => true,
}

macro_rules! numbers {
    ($(($key:literal, $lo:expr, $hi:expr, $step:expr, $default:expr),)+) => {
        pub const RANGES: &[(&str, i32, i32, i32, i32)] =
            &[$(($key, $lo, $hi, $step, $default)),+];
        fn level(key: &str) -> Option<(&'static AtomicI32, i32, i32)> {
            match key {
                $($key => {
                    static STATE: AtomicI32 = AtomicI32::new($default);
                    Some((&STATE, $lo, $hi))
                },)+
                _ => None,
            }
        }
    }
}
numbers! {
    ("dynamic_tnt", 0, 2, 1, 1),
    ("dynamic_creeper", 0, 2, 1, 0),
    ("adv_size", 50, 100, 5, 100),
    ("adv_zoom", 50, 200, 10, 100),
    ("adv_details", 0, 2, 1, 0),
    ("adv_order", 0, 1, 1, 0),
    ("adv_lines", 0, 2, 1, 0),
    ("adv_tint", 0, 3, 1, 0),
    ("debug_colors", 0, 4, 1, 0),
    ("debug_gap", 0, 12, 1, 0),
    ("debug_alpha", 0, 255, 1, 111),
    ("debug_margin", 0, 16, 1, 2),
    ("toast_skin", 0, 7, 1, 0),
    ("toast_motion", 0, 3, 1, 0),
    ("toast_anchor", 0, 3, 1, 0),
    ("toast_speed", 50, 200, 10, 100),
    ("mod_sort", 0, 3, 1, 0),
    ("tip_delay", 0, 1500, 50, 500),
    ("rail_width", 120, 224, 2, 170),
    ("lod_memory", 0, 4194304, 1, 128),
    ("grass_memory", 0, 2, 1, 0),
    ("debug_scale", 10, 200, 5, 100),
    ("debug_speed", 100, 300, 5, 100),
    ("debug_clock", 0, 2, 1, 0),
    ("debug_bg_r", 0, 255, 1, 80),
    ("debug_bg_g", 0, 255, 1, 80),
    ("debug_bg_b", 0, 255, 1, 80),
    ("anim_speed", 25, 400, 25, 100),
    ("anim_blend", 0, 2, 1, 0),
    ("grass_layers", 0, 2, 1, 0),
    ("skin_depth", 25, 150, 5, 100),
    ("wheel_speed", 25, 250, 5, 100),
    ("wheel_decay", 40, 200, 5, 100),
    ("hotbar_speed", 10, 80, 1, 35),
    ("hotbar_style", 0, 2, 1, 0),
    ("swap_time", 25, 1000, 25, 250),
    ("world_curve", 0, 2, 1, 0),
    ("world_distance", 8, 128, 4, 32),
    ("door_speed", 50, 400, 5, 100),
    ("trapdoor_speed", 50, 400, 5, 100),
    ("gate_speed", 50, 400, 5, 100),
    ("swap_curve", 0, 2, 1, 0),
    ("chat_time", 50, 1000, 10, 150),
    ("chat_slide", 0, 200, 5, 80),
    ("chat_axis", 0, 3, 1, 0),
    ("chat_field_time", 50, 1000, 10, 170),
    ("chat_field_travel", 0, 24, 1, 8),
    ("ease_speed", 25, 250, 5, 100),
    ("ease_distance", 0, 200, 5, 100),
    ("head_gap", 0, 4, 1, 1),
    ("history_size", 100, 16384, 1, 16384),
    ("food_alpha", 10, 100, 5, 100),
    ("food_lift", 0, 40, 1, 0),
    ("reload_anchor", 0, 4, 1, 0),
    ("reload_width", 40, 240, 5, 100),
    ("reload_height", 1, 8, 1, 2),
    ("reload_color", 0, 4, 1, 0),
    ("box_mode", 0, 3, 1, 0),
    ("box_columns", 3, 9, 1, 9),
    ("bar_height", 1, 4, 1, 1),
    ("bar_opacity", 10, 100, 5, 100),
    ("bar_width", 50, 100, 5, 100),
    ("bar_warn", 0, 30, 1, 0),
    ("visual_rate", 10, 100, 5, 100),
    ("visual_size", 25, 200, 5, 100),
    ("visual_life", 25, 150, 5, 100),
    ("visual_alpha", 10, 100, 5, 100),
    ("visual_range", 4, 32, 2, 32),
    ("reset_delay", 0, 3000, 250, 0),
    ("star_color", 0, 4, 1, 0),
    ("pack_files", 0, 2, 1, 0),
    ("pack_order", 0, 1, 1, 0),
    ("save_pos", 0, 4, 1, 0),
    ("inv_sneak", 0, 2, 1, 0),
    ("wheel_count", 1, 16, 1, 1),
    ("dynamic_level", 10, 100, 5, 100),
    ("dynamic_limit", 1, 15, 1, 15),
    ("dynamic_distance", 4, 128, 4, 128),
    ("toast_width", 130, 230, 2, 162),
    ("toast_height", 32, 84, 2, 70),
    ("toast_padding", 0, 12, 1, 3),
    ("toast_volume", 0, 100, 5, 100),
    ("toast_pitch", 50, 150, 5, 100),
    ("stats_start", 0, 2, 1, 0),
    ("stats_sort", 0, 2, 1, 0),
    ("stats_scroll", 1, 8, 1, 2),
    ("stats_refresh", 1, 10, 1, 1),
    ("adv_step", 5, 50, 5, 10),
    ("adv_delay", 0, 1500, 50, 0),
    ("bbe_sign", 0, 256, 4, 0),
    ("bbe_chest", 0, 256, 4, 0),
    ("bbe_banner", 0, 256, 4, 0),
    ("bbe_shulker", 0, 256, 4, 0),
    ("bbe_pot", 0, 256, 4, 0),
    ("bbe_bell", 0, 256, 4, 0),
    ("bbe_golem", 0, 256, 4, 0),
    ("iris_order", 0, 3, 1, 0),
    ("iris_row", 14, 32, 1, 20),
    ("mini_range", 8, 96, 8, 48),
    ("world_zoom", 0, 5, 1, 2),
    ("map_color", 0, 4, 1, 0),
    ("etf_blink_time", 0, 20, 1, 0),
    ("etf_blink_rate", 0, 400, 10, 0),
    ("soul_scale", 100, 400, 25, 200),
}
static BBE_LIMITS: AtomicBool = AtomicBool::new(false);
pub fn set_number(key: &str, value: i32) {
    if let Some((state, lo, hi)) = level(key) {
        state.store(value.clamp(lo, hi), Ordering::Relaxed);
        if key.starts_with("bbe_") {
            BBE_LIMITS.store(
                RANGES
                    .iter()
                    .any(|r| r.0.starts_with("bbe_") && number(r.0) > 0),
                Ordering::Relaxed,
            );
        }
    }
}
pub fn block_limits_active() -> bool {
    BBE_LIMITS.load(Ordering::Relaxed) && enabled("bbe")
}
fn block_limit_key(id: &str) -> Option<&'static str> {
    let name = id.strip_prefix("minecraft:").unwrap_or(id);
    match name {
        "chest" | "trapped_chest" | "ender_chest" => Some("bbe_chest"),
        "bell" => Some("bbe_bell"),
        "decorated_pot" => Some("bbe_pot"),
        _ if name.ends_with("_sign") => Some("bbe_sign"),
        _ if name.ends_with("_banner") => Some("bbe_banner"),
        _ if name == "shulker_box" || name.ends_with("_shulker_box") => Some("bbe_shulker"),
        _ if name.ends_with("copper_chest") => Some("bbe_chest"),
        _ if name.ends_with("copper_golem_statue") => Some("bbe_golem"),
        _ => None,
    }
}
pub fn block_limit(id: &str) -> i32 {
    block_limit_key(id).map_or(0, number)
}
#[test]
fn block_limits_cover_variants_but_skip_unrelated_blocks() {
    assert_eq!(
        block_limit_key("minecraft:oak_wall_hanging_sign"),
        Some("bbe_sign")
    );
    assert_eq!(block_limit_key("black_shulker_box"), Some("bbe_shulker"));
    assert_eq!(
        block_limit_key("minecraft:waxed_oxidized_copper_chest"),
        Some("bbe_chest")
    );
    assert_eq!(block_limit_key("minecraft:chest_minecart"), None);
    assert_eq!(block_limit_key("minecraft:stone"), None);
}
pub fn cave_visibility() -> bool {
    !enabled("more_culling") || enabled("cave_culling")
}
pub fn number(key: &str) -> i32 {
    level(key).map_or(0, |(v, _, _)| v.load(Ordering::Relaxed))
}
fn on(key: &str) -> bool {
    flag(key).is_some_and(|v| v.load(Ordering::Relaxed))
}
static REDUCED: AtomicBool = AtomicBool::new(false);
pub fn enabled(key: &str) -> bool {
    if REDUCED.load(Ordering::Relaxed)
        && matches!(
            key,
            "scroll"
                | "debug_animate"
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
    if !on(key) {
        return false;
    }
    match key {
        "scroll" | "smooth_hotbar" => on("smooth_scrolling"),
        "input_motion" | "message_motion" | "message_fade" | "hide_indicator" => {
            on("chat_animation")
        }
        "bar_hud" | "bar_inventory" => on("effect_bars"),
        "mouse_wheel" | "mouse_place" | "mouse_collect" | "mouse_shift" => on("mouse_tweaks"),
        _ => true,
    }
}
/// SmoothGUI 2.1.2 moves only the outline. Keep fractional progress until drawing.
pub fn hotbar_step(current: f32, target: f32, dt: f32) -> f32 {
    let delta = target - current;
    if delta.abs() < 1. {
        target
    } else {
        let step = dt.clamp(0., 0.1) * number("hotbar_speed") as f32;
        match number("hotbar_style") {
            1 => current + delta * (1. - (-step).exp()),
            2 => current + delta.clamp(-20. * step, 20. * step),
            _ => current + delta * step.min(1.),
        }
    }
}
pub fn sender(line: &str) -> Option<(usize, &str)> {
    let mut text = line.trim_start();
    while text.starts_with('[') {
        text = text.split_once(']')?.1.trim_start();
    }
    let name = if let Some(t) = text.strip_prefix('<') {
        t.split_once('>')?.0.trim_start_matches('~')
    } else if let Some((n, _)) = text.split_once(": ").filter(|(n, _)| !n.contains(' ')) {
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
            (" joined the game", "head_joins"),
            (" left the game", "head_joins"),
            (" whispers to you: ", "head_whisper"),
            (" was slain by ", "head_deaths"),
            (" was killed by ", "head_deaths"),
            (" has made the advancement ", "head_awards"),
        ]
        .iter()
        .any(|(s, k)| text[name.len()..].starts_with(s) && enabled(k))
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
    if let Some(v) = flag(key) {
        v.store(on, Ordering::Relaxed);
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
        let mut impulse = distance.clamp(-10.0, 10.0) * 0.5 * number("wheel_speed") as f64 / 100.;
        if self.velocity == 0.0 || impulse.signum() != self.velocity.signum() {
            impulse *= 2.5;
        }
        self.velocity = self.velocity
            * 0.975f64.powf(500.0 * self.ticks / number("wheel_decay") as f64)
            + impulse;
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
        let decay = 1000. / number("wheel_decay") as f64;
        let speed = self.velocity * 0.975f64.powf(self.ticks * decay);
        if speed.abs() < 1.0 {
            return None;
        }
        let k = -decay * 0.975f64.ln();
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
                if !enabled("wheel_bounce") {
                    pos = pos.clamp(0., limit);
                }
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
