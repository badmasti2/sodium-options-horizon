//! The mod's options, on its page in Options > Mods (its Config button).
//! The game draws them with its own widgets and keeps the player's values in
//! `horizon-mods/.horizon-mod-data/bobby_horizon/`; the labels come from
//! `assets/bobby_horizon/lang/*.json`.
use mod_api::ClientHost;
use std::time::Duration;

pub const ENABLED: &str = "bobby";
pub const DISTANCE: &str = "bobby_distance";
pub const DELETE_AFTER_DAYS: &str = "bobby_delete_after_days";

/// Off until the player turns it on: some servers don't allow seeing terrain past their view
/// distance (the registry's rule for such features), so the player checks first.
const ENABLED_DEFAULT: bool = false;
const DISTANCE_DEFAULT: f64 = 32.0;

pub struct Settings {
    pub enabled: bool,
    pub no_block_entities: bool,
    /// Chunks around the player kept and filled from the cache.
    pub distance: i32,
    /// `None`: keep cached chunks forever (the slider at 0).
    pub delete_after: Option<Duration>,
}

impl Settings {
    pub fn read(host: &dyn ClientHost) -> Self {
        let days = host.setting_f64(DELETE_AFTER_DAYS).unwrap_or(0.0).round();
        Settings {
            enabled: host.setting_bool(ENABLED).unwrap_or(ENABLED_DEFAULT)
                && host.replay_state().is_none(),
            no_block_entities: host.setting_bool("bobby_no_entities").unwrap_or(true),
            distance: host
                .setting_f64(DISTANCE)
                .unwrap_or(DISTANCE_DEFAULT)
                .round() as i32,
            delete_after: (days >= 1.0).then(|| Duration::from_secs(days as u64 * 86_400)),
        }
    }
}
