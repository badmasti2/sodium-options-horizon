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
    "wheel_position" => false,
    "toast_ignore_task" => false,
    "toast_ignore_goal" => false,
    "toast_ignore_challenge" => false,
    "head_aliases" => true,
    "world_dripleaves" => true,
    "world_campfires" => true,
    "world_portal_frames" => true,
    "door_redstone" => true,
    "trapdoor_redstone" => true,
    "gate_redstone" => true,
    "armor_push_boss" => true,
    "armor_push_status" => true,
    "armor_push_subs" => true,
    "save_toast" => true,
    "reload_rgb" => false,
    "reload_fade" => false,
    "box_hints" => true,
    "food_preview" => true,
    "food_health" => true,
    "food_exhaustion" => true,
    "food_offhand" => true,
    "food_tool_always" => true,
    "map_zoom_label" => true,
    "map_zoom_buttons" => true,
    "map_hover_biome" => true,
    "map_show_disabled" => false,
    "map_point_bg" => true,
    "stat_follow" => true,
    "adv_show_coords" => false,
    "adv_shift" => false,
    "adv_colored" => false,
    "world_buttons" => true,
    "world_levers" => true,
    "world_repeaters" => true,
    "world_cauldrons" => true,
    "world_composters" => true,
    "water_colored" => true,
    "head_system" => true,
    "head_smart" => true,
    "head_offset" => false,
    "bobby_no_entities" => true,
    "freecam_show_player" => true,
    "freecam_damage" => true,
    "wind_enabled" => true,
    "grass_simple" => false,
    "cape_optifine" => true,
    "cape_laby" => false,
    "cape_mcm" => false,
    "cape_cosmetica" => false,
    "cape_elytra" => true,
    "armor_reversed" => false,
    "armor_icons" => true,
    "armor_warnings" => true,
    "armor_break_sound" => true,
    "armor_offhand" => true,
    "armor_mainhand" => false,
    "freecam" => true,
    "freecam_noclip" => true,
    "zoomify" => true,
    "jei" => true,
    "bobby" => false,
    "falling_leaves" => true,
    "voice_chat" => false,
    "voice_own" => true,
    "voice_names" => true,
    "voice_status" => true,
    "replay_mod" => true,
    "flowing_capes" => true,
    "sound_physics" => true,
    "spr_voice" => true,
    "spr_self" => false,
    "spr_bounces_view" => false,
    "spr_occlusion_view" => false,
    "spr_ambient" => false,
    "spr_strict" => false,
    "presence_footsteps" => true,
    "pf_boots" => true,
    "pf_multi" => true,
    "pf_gallop" => false,
    "armor_hud" => true,
    "capes" => false,
    "drop_from_player_placed_blocks" => true,
    "leaves_on_block_hit" => true,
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
    "etf_prevent_base" => true,
    "etf_always_e" => true,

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
    ("wheel_order", 0, 1, 1, 1),
    ("wheel_scale", 0, 1, 1, 0),
    ("toast_offset_x", -200, 200, 1, 0),
    ("toast_offset_y", -200, 200, 1, 0),
    ("toast_title", 0, 3, 1, 0),
    ("toast_subtitle", 0, 3, 1, 0),
    ("dripleaf_speed", 50, 400, 5, 100),
    ("campfire_speed", 50, 400, 5, 100),
    ("portal_frame_speed", 50, 400, 5, 100),
    ("dripleaf_curve", 0, 2, 1, 1),
    ("portal_frame_curve", 0, 2, 1, 0),
    ("trapdoor_curve", 0, 2, 1, 0),
    ("gate_curve", 0, 2, 1, 1),
    ("cape_height", 4, 16, 1, 6),
    ("reload_type", 0, 2, 1, 0),
    ("skin_base", 1001, 1400, 1, 1150),
    ("skin_width", 1001, 1400, 1, 1050),
    ("skin_head", 1001, 1250, 1, 1180),
    ("skin_hand", 1020, 1300, 1, 1100),
    ("box_merge", 0, 2, 1, 0),
    ("box_order", 0, 1, 1, 0),
    ("food_flash", 0, 100, 5, 65),
    ("map_point_scale", 50, 500, 50, 100),
    ("adv_rotation", 1, 10, 1, 3),
    ("bar_ambient", 0, 400, 1, 90),
    ("bar_max_time", 0, 3600, 1, 0),
    ("bar_mode", 0, 2, 1, 0),
    ("bar_track_alpha", 0, 100, 1, 50),
    ("bar_track", 0, 15, 1, 0),
    ("bar_good", 0, 15, 1, 15),
    ("bar_bad", 0, 15, 1, 15),
    ("bar_neutral", 0, 15, 1, 15),
    ("bar_hud_dir", 0, 3, 1, 0),
    ("bar_hud_pad", 0, 11, 1, 3),
    ("bar_hud_along", -16, 16, 1, 0),
    ("bar_hud_across", -8, 16, 1, 2),
    ("bar_inv_dir", 0, 3, 1, 0),
    ("bar_inv_pad", 0, 11, 1, 4),
    ("bar_inv_along", -16, 16, 1, 0),
    ("bar_inv_across", -8, 16, 1, 3),
    ("button_speed", 50, 400, 5, 100),
    ("lever_speed", 50, 400, 5, 100),
    ("repeater_speed", 50, 400, 5, 100),
    ("cauldron_speed", 50, 400, 5, 100),
    ("composter_speed", 50, 400, 5, 100),
    ("button_curve", 0, 2, 1, 2),
    ("lever_curve", 0, 2, 1, 0),
    ("repeater_curve", 0, 2, 1, 1),
    ("cauldron_curve", 0, 2, 1, 1),
    ("composter_curve", 0, 2, 1, 1),
    ("water_density", 0, 100, 1, 10),
    ("water_radius", 0, 64, 1, 16),
    ("head_detection", 0, 2, 1, 0),
    ("head_position", 0, 1, 1, 0),
    ("freecam_vertical", 5, 800, 5, 100),
    ("leaf_size", 1, 10, 1, 5),
    ("leaf_lifespan", 100, 600, 1, 200),
    ("starting_spawn_radius", 0, 23, 1, 0),
    ("cape_provider", 0, 4, 1, 0),
    ("voice_size", 10, 1000, 1, 100),
    ("voice_status_x", -500, 500, 1, 16),
    ("voice_status_y", -500, 500, 1, -16),
    ("voice_group_size", 10, 1000, 1, 200),
    ("voice_axis", 0, 1, 1, 0),
    ("voice_group_x", -500, 500, 1, 4),
    ("voice_group_y", -500, 500, 1, 4),
    ("armor_anchor", 0, 4, 1, 4),
    ("armor_side", 0, 1, 1, 0),
    ("armor_offset_x", -200, 200, 1, 0),
    ("armor_offset_y", -200, 200, 1, 0),
    ("armor_style", 0, 3, 1, 0),
    ("armor_vertical", 0, 1, 1, 0),
    ("armor_shown", 0, 3, 1, 2),
    ("armor_offhand_slot", 0, 2, 1, 1),
    ("armor_durability", 0, 2, 1, 0),
    ("armor_min_durability", 0, 100, 1, 20),
    ("armor_min_percent", 0, 100, 1, 10),
    ("armor_bob", 0, 10, 1, 3),
    ("freecam_speed", 5, 800, 5, 100),
    ("bobby_distance", 2, 64, 1, 32),
    ("bobby_delete_after_days", 0, 365, 1, 0),
    ("cape_style", 0, 1, 1, 0),
    ("cape_wind", 0, 2, 1, 1),
    ("cape_gravity", 25, 200, 5, 100),
    ("cape_movement", 0, 200, 5, 100),
    ("leaf_spawn_rate", 0, 40, 1, 20),
    ("conifer_leaf_spawn_rate", 0, 40, 1, 0),
    ("snowflake_spawn_rate", 0, 40, 1, 30),
    ("minimum_free_space_below", 1, 20, 1, 1),
    ("max_decay_leaves", 0, 30, 1, 9),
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
    ("toast_anchor", 0, 8, 1, 0),
    ("toast_speed", 50, 200, 10, 100),
    ("mod_sort", 0, 3, 1, 0),
    ("tip_delay", 0, 1500, 50, 500),
    ("rail_width", 120, 224, 2, 170),
    ("lod_memory", 0, 4194304, 1, 128),
    ("grass_memory", 0, 3, 1, 0),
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
    ("wheel_speed", 20, 500, 1, 100),
    ("wheel_decay", 24, 252, 1, 100),
    ("wheel_pushback", 10, 200, 1, 100),
    ("hotbar_speed", 10, 80, 1, 35),
    ("hotbar_style", 0, 2, 1, 0),
    ("swap_time", 25, 1000, 25, 250),
    ("world_curve", 0, 2, 1, 0),
    ("world_distance", 8, 128, 4, 32),
    ("door_speed", 50, 400, 5, 100),
    ("trapdoor_speed", 50, 400, 5, 100),
    ("gate_speed", 50, 400, 5, 100),
    ("swap_curve", 0, 3, 1, 0),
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
    ("spr_gain", 10, 200, 1, 100),
    ("spr_light", 10, 200, 1, 100),
    ("spr_distance", 10, 1600, 10, 150),
    ("spr_fade", 0, 512, 1, 0),
    ("spr_absorb", 10, 400, 1, 100),
    ("spr_variation", 0, 1600, 1, 35),
    ("spr_reflect", 10, 400, 1, 50),
    ("spr_occ", 0, 1000, 1, 100),
    ("spr_air", 0, 500, 1, 100),
    ("spr_water", 0, 100, 1, 90),
    ("spr_rays", 8, 64, 1, 32),
    ("spr_bounces", 2, 64, 1, 4),
    ("spr_partial", 0, 100, 1, 25),
    ("spr_maxray", 1, 128, 1, 16),
    ("spr_maxocc", 0, 1024, 1, 64),
    ("spr_range", 0, 512, 1, 512),
    ("pf_volume", 0, 100, 1, 70),
    ("pf_self", 0, 100, 1, 100),
    ("pf_players", 0, 100, 1, 100),
    ("pf_hostile", 0, 100, 1, 100),
    ("pf_passive", 0, 100, 1, 100),
    ("pf_speed", -100, 100, 1, 0),
    ("pf_wet", 0, 100, 1, 50),
    ("pf_foliage", 0, 100, 1, 100),
    ("pf_entities", 0, 2, 1, 0),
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
// The pack's default player images change only on a successful reload.
pub static SKIN_PACK: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

// Scale about the baked overlay center. Horizon already expanded the bare cube
// by one pixel on hats and half a pixel elsewhere. Keep elbow and knee seams joined.
pub fn voxel_scale(layer: usize, slim: bool, sizes: [i32; 3]) -> [f32; 3] {
    let [base, torso, head] = sizes.map(|n| n as f32 / 1000.);
    if layer == 0 {
        return [head * 8. / 9.; 3];
    }
    let (width, x) = match layer {
        1 => (8., torso),
        2 | 3 if slim => (3., base),
        _ => (4., base),
    };
    [x * width / (width + 0.5), 1., base * 4. / 4.5]
}

#[test]
fn voxel_sizes_follow_body_shape_and_perspective() {
    let check = |got: f32, want: f32| assert!((got-want).abs() < 1e-5);
    let sizes = [1150, 1050, 1180];
    check(voxel_scale(0, false, sizes)[1]*9., 9.44);
    check(voxel_scale(1, false, sizes)[0]*8.5, 8.4);
    check(voxel_scale(1, false, sizes)[2]*4.5, 4.6);
    check(voxel_scale(2, true, sizes)[0]*3.5, 3.45);
    check(voxel_scale(3, false, [1100;3])[0]*4.5, 4.4);
    check(voxel_scale(4, true, sizes)[0]*4.5, 4.6);
    assert_eq!(voxel_scale(5, false, sizes)[1], 1.);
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
/// Raw HudBatch vertices use ABGR. Text components and the high-level UI use ARGB.
pub const fn hud_abgr(color: u32) -> u32 {
    let [a, r, g, b] = color.to_be_bytes();
    u32::from_le_bytes([r, g, b, a])
}
#[test]
fn hud_colors_preserve_alpha_and_hue() {
    assert_eq!(hud_abgr(0x80ffaa00).to_le_bytes(), [255, 170, 0, 128]);
}
pub fn sender(line: &str) -> Option<(usize, &str)> {
    fn tags(mut s: &str) -> Option<&str> {
        s = s.trim_start();
        while s.starts_with('[') {
            s = s.split_once(']')?.1.trim_start();
        }
        Some(s)
    }
    let text = tags(line)?;
    let (name, rest) = if let Some(t) = text.strip_prefix('<') {
        (tags(t.split_once('>')?.0)?.trim_start_matches('~'), None)
    } else if let Some((n, _)) = text.split_once(": ").filter(|(n, _)| !n.contains(' ')) {
        (n.trim_start_matches('~'), None)
    } else {
        let (n, rest) = text.split_once(' ')?;
        (n, Some(rest))
    };
    if name.is_empty() || name.len() > 16 || !name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_') {
        return None;
    }
    if let Some(rest) = rest {
        let group = if ["joined the game", "left the game", "(formerly known as "].iter().any(|s| rest.starts_with(s)) {
            "head_joins"
        } else if rest.starts_with("whispers to you: ") {
            "head_whisper"
        } else if ["has made the advancement ", "has reached the goal ", "has completed the challenge "].iter().any(|s| rest.starts_with(s)) {
            "head_awards"
        } else if ["was slain by ", "was killed by ", "was shot by ", "was blown up by ", "fell from ", "fell off ", "fell out of the world", "tried to swim in lava", "blew up", "drowned", "burned to death", "went up in flames", "starved to death", "hit the ground too hard", "suffocated in a wall", "died"].iter().any(|s| rest.starts_with(s)) {
            "head_deaths"
        } else {
            return None;
        };
        if !enabled(group) {
            return None;
        }
    }
    // Derive the offset from the subslice, even if the rank repeats the username.
    Some((name.as_ptr() as usize - line.as_ptr() as usize, name))
}
pub fn update(key: &str, on: bool) {
    if key == "zoomify" && !on && enabled("zoomify") {
        crate::zoomify::cancel();
    }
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
        // The Java wheel handler halves elapsed time when adding another impulse.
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
            let strength = number("wheel_pushback") as f64 / 100.;
            let after = ((excess.abs() + 4.) * (-dt * strength / 0.96).exp() - 4.).max(0.);
            pos = bound
                + if !enabled("wheel_bounce") || after < 0.2 {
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
            ("[✦] <[Team] ~Alex> hi", "Alex"),
            ("[18:22] <[Scout] ~Scout> hi", "Scout"),
            ("[18:22] Sam has reached the goal [Goal]", "Sam"),
            ("Bob fell out of the world", "Bob"),
            ("Jack99: <Bob> hi", "Jack99"),
        ] {
            let (start, parsed) = sender(line).unwrap();
            assert_eq!(parsed, name);
            assert!(line[start..].starts_with(name));
        }
        assert_eq!(sender("✦ <Ann>"), None);
        let s = "[08:25] <[VIP] ~VIP> howdy";
        assert_eq!(sender(s).unwrap().0, s.rfind("VIP").unwrap());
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
    fn repeated_wheel_input_keeps_half_the_elapsed_decay() {
        let mut s = ScrollMotion::default();
        s.wheel(10.);
        s.ticks = 1.;
        s.wheel(1.);
        assert!((s.velocity - (12.5 * 0.975f64.powi(5) + 0.5)).abs() < 1e-6);
        assert_eq!(s.ticks, 0.);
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

/// Shift requests a preview. Alt swaps compact and full. Keep the existing
/// Shift shortcut for Always Full when the host has no Alt binding.
pub fn box_preview(mode: i32, shift: bool, alt: bool) -> (bool, bool) {
    let show = shift || matches!(mode, 1 | 2);
    let swap = matches!(mode, 2 | 3);
    (show, show && (swap != (alt || (mode == 2 && shift))))
}

#[test]
fn preview_modifier_changes_order_without_overriding_visibility() {
    assert_eq!(box_preview(0, false, true), (false, false));
    assert_eq!(box_preview(0, true, false), (true, false));
    assert_eq!(box_preview(0, true, true), (true, true));
    assert_eq!(box_preview(1, false, true), (true, true));
    assert_eq!(box_preview(2, false, false), (true, true));
    assert_eq!(box_preview(2, true, false), (true, false));
    assert_eq!(box_preview(2, false, true), (true, false));
    assert_eq!(box_preview(3, true, false), (true, true));
    assert_eq!(box_preview(3, true, true), (true, false));
}

thread_local! {
    // Sampled by the chat insertion hook before Horizon rebases the scroll position.
    pub static READING_HISTORY: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    pub static READING_OLDEST: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Horizon shares a single Arc<str> across the wrapped lines of each message.
/// Count consecutive lines by identity so identical consecutive messages stay distinct.
pub fn arriving_rows<'a>(
    messages: u64, page: usize, at: impl Fn(usize) -> Option<&'a str>,
) -> usize {
    let mut left = messages;
    let mut last = None;
    for row in 0..page {
        let Some(msg) = at(row) else { return row };
        if !last.is_some_and(|prev: &str| std::ptr::eq(prev, msg)) {
            if left == 0 { return row; }
            left -= 1;
            last = Some(msg);
        }
    }
    page
}

#[test]
fn wrapped_and_repeated_chat_messages_fade_by_arrival() {
    let a = String::from("same");
    let b = a.clone();
    let rows = [a.as_str(), a.as_str(), b.as_str(), "old"];
    let at = |n| rows.get(n).copied();
    assert_eq!(arriving_rows(0, 8, at), 0);
    assert_eq!(arriving_rows(1, 8, at), 2);
    assert_eq!(arriving_rows(2, 8, at), 3);
    assert_eq!(arriving_rows(4, 8, at), 4);
    assert_eq!(arriving_rows(1, 1, at), 1);
}

pub fn reload_color(rgb: u32, rainbow: bool, fade: bool, progress: f32, seconds: f32) -> u32 {
    let p = progress.clamp(0., 1.);
    // RRLS uses the complement of InOutQuint as opacity, down to alpha 4.
    let opacity = if !fade { 1. } else if p < 0.5 {
        1. - 16. * p.powi(5)
    } else {
        16. * (1. - p).powi(5)
    };
    let alpha = (4. + 251. * opacity).ceil() as u32;
    let channels = if rainbow {
        let channel = |phase: f32| ((1. + (seconds * 0.5 + phase).sin()) * 127.5) as u32;
        (channel(0.) << 16) | (channel(2.) << 8) | channel(4.)
    } else {
        rgb & 0xffffff
    };
    (alpha << 24) | channels
}

#[test]
fn reload_progress_has_independent_color_and_opacity() {
    assert_eq!(reload_color(0xff66aaff, false, false, 1., 0.), 0xff66aaff);
    assert_eq!(reload_color(0xffffff, false, true, 0.5, 0.), 0x82ffffff);
    assert_eq!(reload_color(0, true, true, 1., 1.) >> 24, 4);
    assert_ne!(reload_color(0, true, false, 0., 0.), reload_color(0, true, false, 0., 2.));
}
