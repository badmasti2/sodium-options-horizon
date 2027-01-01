//! Sodium-style settings on the released Horizon client.
#[cfg(test)]
extern crate self as sodium_options;
#[cfg(test)]
#[path = "atlas/core.rs"]
mod atlas_tests;
mod appleskin;
pub mod freecam;
pub mod bobby;
pub mod zoomify;
pub mod jei;
pub mod leaves;
pub mod voice;
pub mod replay;
pub mod acoustics;
pub mod armor;
pub mod capes;
pub mod flowing;
pub mod grass;
pub mod regions;
pub mod sheets;
pub mod fusion_models;
pub mod panel;
pub mod better_f3;
pub mod chat_heads;
pub mod status;
mod catalog;
pub mod features;
pub mod swap_curve;
mod menu;
mod metadata;
mod mouse_tweaks;
pub mod mount_hud;
pub mod platform;
pub mod soul;
pub mod statistics;
use menu::Menu;
pub use menu::worlds;
use mod_api::{self, ClientHost, Flow, Hooks, Registrar, RegistrationContext, SettingSpec};
use std::sync::{
    LazyLock, Mutex, MutexGuard,
    atomic::{AtomicBool, Ordering},
};

const ID: &str = "sodium_options";
const PREFS: &[(&str, bool)] = &[
    ("icons", true),
    ("colors", true),
    ("collapse", true),
    ("shift", true),
    ("tips", true),
    ("reduced", false),
    ("compact", false),
    ("coffee", true),
    ("appleskin", true),
    ("show_saturation", true),
    ("show_tooltip", true),
    ("group_labels", true),
];

fn preference_default(name: &str) -> Option<String> {
    PREFS
        .iter()
        .chain(features::KEYS)
        .find(|(key, _)| *key == name)
        .map(|(_, value)| value.to_string())
        .or_else(|| {
            features::RANGES
                .iter()
                .find(|r| r.0 == name)
                .map(|r| r.4.to_string())
        })
}
#[derive(Default)]
struct Mod {
    replay: replay::ReplayStudio,
    voice: voice::Mod,
    zoomify: zoomify::Mod,
    freecam: freecam::Mod,
    bobby: bobby::Mod,
    jei: jei::Jei,
    leaves: leaves::Mod,
    voice_running: AtomicBool,
}

pub struct Installed {
    pub id: String,
    pub name: String,
    pub enabled: bool,
    pub detail: String,
    pub config: bool,
}
#[derive(Default)]
pub struct Request {
    pub refresh: bool,
    pub refresh_chat: bool,
    pub reload_packs: bool,
    pub history: bool,
    pub go: Option<&'static str>,
    pub click: bool,
    pub edits: Vec<(&'static str, String)>,
    pub open_config: Option<String>,
    pub shader: Option<String>,
    pub shader_drops: Vec<std::path::PathBuf>,
}
static ACTIVE: AtomicBool = AtomicBool::new(false);
static OPEN_MODS: AtomicBool = AtomicBool::new(false);
static UI: LazyLock<Mutex<Menu>> = LazyLock::new(Default::default);
fn ui() -> MutexGuard<'static, Menu> {
    UI.lock().unwrap_or_else(|err| err.into_inner())
}

pub fn take_mods_button() -> bool {
    OPEN_MODS.load(Ordering::Relaxed) && OPEN_MODS.swap(false, Ordering::Relaxed)
}
pub fn set_pause_button(rect: Option<[f32; 4]>) {
    ui().pause_button = rect;
}
pub fn menu_route() -> (usize, usize) {
    let s = ui();
    (s.group, s.tab)
}
pub fn open_debug_settings() {
    ui().jump = Some(catalog::DEBUG);
}
pub fn left_options() {
    if ACTIVE.load(Ordering::Relaxed) {
        ACTIVE.store(false, Ordering::Relaxed);
        let mut ui = ui();
        ui.close();
    }
}
pub fn request(page: &'static str) -> Request {
    ACTIVE.store(true, Ordering::Relaxed);
    let mut state = ui();
    let confirming = page == "key_binds" && state.page == "reset_keys";
    if state.page != page && (!confirming || state.pending.go.is_some()) {
        state.on_page(page);
    }
    std::mem::take(&mut state.pending)
}
pub fn ask_reset_keys() {
    let mut state = ui();
    if state.page != "reset_keys" {
        state.on_page("reset_keys");
        state.pending.click = true;
    }
}
pub fn receive(options: &str, graphics: &str, extras: &str, mods: Vec<Installed>) {
    let mut state = ui();
    state.receive(options, graphics, extras, mods);
}
pub fn shader_list(packs: Vec<(String, String, bool)>, current: &str, last: &str, in_world: bool) {
    let mut state = ui();
    state.shaders.load(packs, current, last);
    state.shaders.in_world = in_world;
}
pub use menu::import_shader;
pub fn take_title_click() -> Option<&'static str> {
    ui().title_click.take()
}
pub fn rejected(key: &str) {
    let mut state = ui();
    state.error = format!("Horizon could not apply {key}");
    state.pending.refresh = true;
}
fn intercept(state: &Menu, screen: &mod_api::ScreenView<'_>) -> bool {
    screen.id == "options"
        && !state.bypass
        && matches!(
            state.page,
            "video" | "mods" | "main" | "iris" | "reset_keys"
        )
}
fn only_options(screen: &mod_api::ScreenView<'_>) -> bool {
    screen.id == "options" && ACTIVE.load(Ordering::Relaxed)
}

// Horizon stages the resource overlay and prepares listeners on the same
// loader thread. Transfer the selector table into that reload's apply step.
// A failed prepare or a discarded pack drops it without touching live rules.
thread_local! {
    static NEXT_RULES: std::cell::Cell<Option<Box<dyn mod_api::ReloadApply>>> =
        const { std::cell::Cell::new(None) };
}

pub fn stage_entity_rules(block_heads: bool, publish: impl FnOnce() + Send + 'static) {
    NEXT_RULES.set(Some(<dyn mod_api::ReloadApply>::new(move || {
        publish();
        chat_heads::set_pack_policy(block_heads);
        features::SKIN_PACK.fetch_add(1, Ordering::Relaxed);
    })));
}

struct EntityReload;
impl mod_api::ClientReloadListener for EntityReload {
    fn prepare(
        &self,
        _: &mod_api::ClientReloadContext,
    ) -> Result<Box<dyn mod_api::ReloadApply>, mod_api::ReloadResourceError> {
        Ok(NEXT_RULES.take().unwrap_or_else(|| <dyn mod_api::ReloadApply>::new(|| {})))
    }
}

#[test]
fn discarded_entity_reload_keeps_live_rules() {
    use std::sync::{Arc, atomic::AtomicUsize};
    let value = Arc::new(AtomicUsize::new(1));
    let next = |n| {
        let value = value.clone();
        stage_entity_rules(false, move || { value.store(n, Ordering::Relaxed); });
        NEXT_RULES.take().unwrap()
    };
    drop(next(2));
    let ready = next(3);
    assert_eq!(value.load(Ordering::Relaxed), 1);
    ready.apply();
    assert_eq!(value.load(Ordering::Relaxed), 3);
    assert!(NEXT_RULES.take().is_none());
}

#[mod_api::horizon_mod]
impl Hooks for Mod {
    fn add_client_reload_listeners(
        &self,
        _: &dyn ClientHost,
        event: &mut mod_api::AddClientReloadListenersEvent<'_>,
    ) {
        if let Err(error) = event.listeners.add_listener(
            mod_api::Identifier::parse("sodium_options:entity_rules").unwrap(),
            mod_api::FileToIdConverter::json("sodium_options/entity_rules").unwrap(),
            std::sync::Arc::new(EntityReload),
        ) {
            eprintln!("Sodium Options: could not register entity rules: {error:?}");
        }
    }

    fn play_sound(&self, _: &dyn mod_api::LoopContext, event: &mut mod_api::PlaySoundEvent<'_>) {
        acoustics::play(event);
    }
    fn play_sound_source(&self, _: &dyn mod_api::LoopContext, event: &mut mod_api::PlaySoundSourceEvent<'_>) {
        acoustics::started(event.sound);
    }
    fn entity_footstep(&self, host: &dyn ClientHost, event: &mut mod_api::EntityFootstepEvent<'_>) -> mod_api::Flow {
        acoustics::step(host,event)
    }
    fn client_tick_post(&self, host: &mut dyn ClientHost, event: &mut mod_api::ClientTickPostEvent) {
        self.zoomify.client_tick_post(host, event);
        self.freecam.client_tick_post(host, event);
        acoustics::tick(host);
        armor::tick(host);
        capes::online::tick(host);
        self.bobby.client_tick_post(host, event);
        if features::enabled("jei") { self.jei.client_tick_post(host, event); }
        mouse_tweaks::tick(host);
    }
    fn container_mouse_input_pre(
        &self,
        host: &mut dyn ClientHost,
        event: &mut mod_api::ContainerMouseInputPreEvent,
    ) -> Flow {
        mouse_tweaks::handle(host, event)
    }
    fn chat_history_capacity(
        &self,
        host: &dyn ClientHost,
        _: &mut mod_api::ChatHistoryCapacityEvent,
    ) -> Option<u32> {
        let extend = host.setting_bool("more_chat_history").unwrap_or(true);
        features::update("more_chat_history", extend);
        let limit = host.setting_f64("history_size").unwrap_or(16_384.) as i32;
        features::set_number("history_size", limit);
        extend.then(|| features::number("history_size") as u32)
    }

    fn item_model_property(
        &self,
        _: &dyn ClientHost,
        event: &mut mod_api::ItemModelPropertyEvent<'_>,
    ) {
        if let Some(key) = event.property.strip_prefix("sodium_options:")
            && key.starts_with("eat_")
        {
            event.value = features::enabled("eating") && features::enabled(key);
        }
    }
    fn hud_status_layout(&self, _: &mut dyn ClientHost, e: &mut mod_api::HudStatusLayoutEvent<'_>) {
        mount_hud::update(e.facts, e.layout);
    }
    fn register_face_sprite_pickers(&self, _: &RegistrationContext, event: &mut mod_api::RegisterFaceSpritePickersEvent<'_>) {
        grass::register(event);
    }
    fn gui_layer_pre(&self, host: &dyn ClientHost, event: &mut mod_api::GuiLayerPreEvent<'_>) -> Flow {
        if event.layer == "minecraft:player_health" {
            appleskin::underlay(host, event.draw);
        }
        Flow::Continue
    }
    fn gui_layer_post(&self, host: &dyn ClientHost, event: &mut mod_api::GuiLayerPostEvent<'_>) {
        if event.layer == "minecraft:hotbar" {
            armor::draw(host, event.draw);
        } else if event.layer == "minecraft:player_health" {
            appleskin::gui_layer_post(host, event);
        }
    }
    fn item_tooltip(&self, host: &dyn ClientHost, event: &mut mod_api::ItemTooltipEvent<'_>) {
        appleskin::item_tooltip(host, event);
    }
    fn data_pack_files(
        &self,
        _: &mut dyn mod_api::ServerHost,
        e: &mut mod_api::DataPackFilesEvent<'_>,
    ) {
        soul::enchantments(e);
    }
    fn enchant_effect_v2(
        &self,
        _: &mut dyn mod_api::ServerHost,
        e: &mut mod_api::EnchantEffectV2Event<'_>,
    ) {
        if e.kind == "sodium_options:soul_ignite"
            && features::enabled("soul_fire")
            && features::enabled("soul_enchantments")
        {
            soul::mark(e.victim.id());
        }
    }
    fn living_incoming_damage(
        &self,
        _: &mut dyn mod_api::LevelRandomHost,
        e: &mut mod_api::LivingIncomingDamageEvent<'_>,
    ) -> Flow {
        soul::damage(e);
        Flow::Continue
    }
    fn render_player_pre(&self, host: &dyn ClientHost, event: &mut mod_api::RenderPlayerPreEvent<'_>) -> Flow {
        if event.who.local && features::enabled("freecam") && freecam::hide_player(host, event.player.partial) {
            event.cancelled = true;
            return Flow::Cancel;
        }
        Flow::Continue
    }

    fn render_entity_flames_pre(
        &self,
        _: &dyn ClientHost,
        e: &mut mod_api::RenderEntityFlamesPreEvent<'_>,
    ) -> Flow {
        soul::select(e.id);
        Flow::Continue
    }
    fn level_tick_post(&self, host: mod_api::HostSide<'_>, _: &mut mod_api::LevelTickPostEvent) {
        if let mod_api::HostSide::Server(h) = host {
            soul::finish_tick(h);
        }
    }
    fn entity_leave_level(
        &self,
        _: &mut dyn mod_api::ServerHost,
        e: &mut mod_api::EntityLeaveLevelEvent<'_>,
    ) {
        soul::remove(e.entity);
    }
    fn server_started(&self, host: &mut dyn mod_api::ServerHost, _: &mut mod_api::ServerStartedEvent) {
        appleskin::read_rule(host);
    }
    fn game_rule_changed(&self, host: &mut dyn mod_api::ServerHost, event: &mut mod_api::GameRuleChangedEvent<'_>) {
        if event.rule == appleskin::REGEN_RULE { appleskin::read_rule(host); }
    }
    fn server_stopped(&self, _: &mut dyn mod_api::ServerHost, _: &mut mod_api::ServerStoppedEvent) {
        appleskin::REGEN.store(true, std::sync::atomic::Ordering::Relaxed);
        soul::clear();
    }
    fn register(&self, registrar: &mut dyn Registrar, context: &RegistrationContext) {
        registrar.ask_player_exhaustion();
        self.replay.register(registrar, context);
        let _ = voicechat_engine::mix::POSITIONAL_FILTER.set(acoustics::proximity);
        self.voice.register(registrar, context);
        self.zoomify.register(registrar, context);
        self.freecam.register(registrar, context);
        self.jei.register(registrar, context);
        self.leaves.register(registrar, context);
        for (key, label, binding) in [
            ("map", "World Map", "key.keyboard.m"),
            ("create", "New Waypoint", "key.keyboard.b"),
            ("list", "Waypoints", "key.keyboard.u"),
            ("settings", "Map Settings", "key.keyboard.y"),
            ("enlarge", "Enlarge Minimap", "key.keyboard.z"),
            ("zoom_in", "Minimap Zoom In", "key.keyboard.right.bracket"),
            ("zoom_out", "Minimap Zoom Out", "key.keyboard.left.bracket"),
            ("temporary", "Quick Waypoint", "key.keyboard.h"),
        ] {
            registrar.register_key_mapping(mod_api::KeyRegistration::new(key, binding)
                .label(label).category("Maps and Waypoints"));
        }
        // Resource stitching and world loading can precede the first screen event.
        let saved = |key: &str| context.setting(ID, key).ok().flatten();
        for &(key, default) in features::KEYS {
            features::update(
                key,
                saved(key).and_then(|v| v.parse().ok()).unwrap_or(default),
            );
        }
        for &(key, _, _, _, default) in features::RANGES {
            features::set_number(
                key,
                saved(key).and_then(|v| v.parse().ok()).unwrap_or(default),
            );
        }
        features::update("reduced", saved("reduced").as_deref() == Some("true"));
        swap_curve::load(&saved(swap_curve::SETTING).unwrap_or_default());
        if let Err(e) = registrar.register_setting(SettingSpec::text_list(
            swap_curve::SETTING, "Smooth Swapping curve points", [""; 0], 1024,
        )) {
            eprintln!("Smooth Swapping curve setting: {e:?}");
        }
        better_f3::load(&saved(better_f3::SETTING).unwrap_or_default());
        if let Err(e) = registrar.register_setting(SettingSpec::text_list(
            better_f3::SETTING,
            "BetterF3 module layout",
            [""; 0],
            1024,
        )) {
            eprintln!("BetterF3 layout setting: {e:?}");
        }
        for (key, blue) in [("minecraft:soul_fire", true), ("minecraft:fire", false)] {
            let block = registrar.block_key(key);
            registrar.block_part(block, soul::Contact(blue));
        }
        for &(key, min, max, step, default) in features::RANGES {
            let spec = SettingSpec::range(
                key,
                format!("sodium_options.{key}"),
                min as f64,
                max as f64,
                step as f64,
                default as f64,
            );
            if let Err(e) = registrar.register_setting(spec) {
                eprintln!("Sodium Options preference {key}: {e:?}");
            }
        }
        for (name, on) in PREFS.iter().copied().chain(features::KEYS.iter().copied()) {
            if name == "group_labels" { continue; } // Registered with the voice engine.
            let key = format!("sodium_options.{}", name);
            if let Err(e) = registrar.register_setting(SettingSpec::toggle(name, key, on)) {
                eprintln!("Sodium Options preference {name}: {e:?}");
            }
        }
    }
    fn reload_overlay(
        &self,
        host: &dyn ClientHost,
        event: &mut mod_api::ReloadOverlayEvent<'_>,
    ) -> Flow {
        if !host.setting_bool("background_reload").unwrap_or(true) {
            return Flow::Continue;
        }
        if host.setting_bool("progress").unwrap_or(true) {
            let [w, h] = event.draw.size();
            let width = (w - 12.).clamp(1., features::number("reload_width") as f32);
            let height = features::number("reload_height") as f32;
            let anchor = features::number("reload_anchor");
            let x = match anchor {
                1 | 3 => 6.,
                4 => (w - width) * 0.5,
                _ => w - width - 6.,
            };
            let y = if matches!(anchor, 2 | 3) {
                6.
            } else {
                h - height - 6.
            };
            static START: LazyLock<std::time::Instant> = LazyLock::new(std::time::Instant::now);
            let color = features::reload_color(
                [0xffffff, 0x94e4d3, 0xffcc55, 0x66aaff, 0xce8dff][features::number("reload_color") as usize],
                features::enabled("reload_rgb"),
                features::enabled("reload_fade"),
                event.progress, START.elapsed().as_secs_f32(),
            );
            let kind = features::number("reload_type");
            if kind == 0 {
                if features::enabled("reload_track") {
                    let track = (color >> 24) * 136 / 255;
                    event.draw.fill([x, y, width, height], track << 24);
                }
                event.draw.fill([x, y, width * event.progress.clamp(0., 1.), height], color);
            } else {
                let mut line: &str = &event.line;
                if line.is_empty() || event.draw.text_width(line) + 10. > w {
                    line = "Reloading resources...";
                }
                let len = event.draw.text_width(line);
                let left = ((w - len) * 0.5).floor();
                let top = if kind == 1 { 70f32.min(h - 12.) } else { (h - h / 3.).floor() };
                if kind == 2 {
                    let alpha = (color >> 24) * 3 / 5;
                    event.draw.fill([left - 4., top - 3., len + 8., 14.], alpha << 24);
                }
                event.draw.text(line, [left, top], color, true);
            }
        }
        Flow::Cancel
    }
    fn menu_background(&self, _: &dyn ClientHost, event: &mut mod_api::MenuBackgroundEvent<'_>) {
        if event.radius.is_some()
            && ACTIVE.load(Ordering::Relaxed)
            && let Ok(state) = UI.try_lock()
            && state.page == "iris"
            && state.shaders.hidden
        {
            *event.radius = None;
        }
    }
    fn screen_render_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut mod_api::ScreenRenderPreEvent<'_>,
    ) -> Flow {
        if !only_options(event.screen) {
            return Flow::Continue;
        }
        let mut state = ui();
        if !intercept(&state, event.screen) {
            return Flow::Continue;
        }
        if state.read_preferences {
            state.read_preferences = false;
            state.resolve_icons(host);
            for &(k, default) in PREFS {
                state.values.insert(
                    format!("m.{k}"),
                    host.setting_bool(k).unwrap_or(default).to_string(),
                );
            }
            for &(key, _, _, _, default) in features::RANGES {
                let value = host.setting_f64(key).unwrap_or(default as f64) as i32;
                features::set_number(key, value);
                state.values.insert(format!("m.{key}"), value.to_string());
            }
            for &(k, default) in features::KEYS {
                let value = host.setting_bool(k).unwrap_or(default);
                features::update(k, value);
                state.values.insert(format!("m.{k}"), value.to_string());
            }
            if state.page == "mods" {
                for id in host.loaded_mod_ids() {
                    if !state.installed.iter().any(|m| m.id == id) {
                        state.installed.push(Installed {
                            name: id.clone(),
                            id,
                            enabled: true,
                            detail: "Loaded Horizon mod".into(),
                            config: false,
                        });
                    }
                }
                state
                    .installed
                    .sort_by_cached_key(|m| m.name.to_lowercase());
            }
        }
        state.paint(event.draw, event.screen.mouse);
        Flow::Cancel
    }
    fn screen_init_post_v2(
        &self,
        host: &dyn ClientHost,
        event: &mut mod_api::ScreenInitPostV2Event<'_>,
    ) {
        if event.screen.id == "stats" {
            statistics::with(|v| v.reset());
        }
        features::update("reduced", host.setting_bool("reduced").unwrap_or(false));
        for &(key, _, _, _, default) in features::RANGES {
            features::set_number(key, host.setting_f64(key).unwrap_or(default as f64) as i32);
        }
        for &(key, default) in features::KEYS {
            features::update(key, host.setting_bool(key).unwrap_or(default));
        }
        if event.screen.id == "title" {
            swap_curve::load(&host.setting_text_list(swap_curve::SETTING).unwrap_or_default().concat());
            better_f3::load(
                &host
                    .setting_text_list(better_f3::SETTING)
                    .unwrap_or_default()
                    .concat(),
            );
            let mut state = ui();
            state.title_row = None;
            let children = &mut event.children;
            if features::enabled("mod_menu")
                && let Some(mods) = children.iter().find(|c| c.id == "mods")
                && children.iter().any(|c| c.id == "singleplayer")
                && children
                    .iter()
                    .filter(|c| c.bounds[1] >= mods.bounds[1] && c.bounds[3] == 20.)
                    .count()
                    == 6
            {
                state.title_row = Some((
                    mods.bounds[1],
                    children.iter().any(|c| c.id == "friends" && c.active),
                ));
                children.retain(|c| {
                    !matches!(
                        c.id.as_str(),
                        "friends"
                            | "language"
                            | "accessibility-settings"
                            | "mods"
                            | "options"
                            | "quit-game"
                    )
                });
            }
        }
    }
    fn screen_render_post(
        &self,
        host: &dyn ClientHost,
        event: &mut mod_api::ScreenRenderPostEvent<'_>,
    ) {
        if features::enabled("replay_mod") { self.replay.screen_render_post(host, event); }
        if features::enabled("voice_chat") { self.voice.screen_render_post(host, event); }
        if features::enabled("zoomify") { self.zoomify.screen_render_post(host, event); }
        if features::enabled("jei") { self.jei.screen_render_post(host, event); }
        worlds::indicator(host, event.draw);
        if event.screen.id == "title" {
            ui().title_buttons(event.draw, event.screen.mouse);
        } else if event.screen.id == "paused" && features::enabled("mod_menu") {
            ui().pause_icon(event.draw, event.screen.mouse);
        } else if only_options(event.screen) && !features::enabled("mod_menu") {
            let mut state = ui();
            if state.page == "mods" && state.bypass {
                state.recovery_button(event.draw, event.screen.mouse);
            }
        } else if worlds::on_list(event.screen.id) {
            worlds::render(event.draw, event.screen.mouse);
        }
    }
    fn screen_mouse_button_pressed_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut mod_api::ScreenMouseButtonPressedPreEvent<'_>,
    ) -> Flow {
        if features::enabled("replay_mod") && matches!(self.replay.screen_mouse_button_pressed_pre(host, event), Flow::Cancel) { return Flow::Cancel; }
        if features::enabled("voice_chat") && matches!(self.voice.screen_mouse_button_pressed_pre(host, event), Flow::Cancel) { return Flow::Cancel; }
        if features::enabled("zoomify") && matches!(self.zoomify.screen_mouse_button_pressed_pre(host, event), Flow::Cancel) { return Flow::Cancel; }
        if features::enabled("jei") && matches!(self.jei.screen_mouse_button_pressed_pre(host, event), Flow::Cancel) { return Flow::Cancel; }
        if statistics::on(event.screen.id)
            && statistics::with(|v| v.press(event.screen.mouse, event.button))
        {
            return Flow::Cancel;
        }
        let p = event.screen.mouse;
        if worlds::on_list(event.screen.id) && worlds::press(p, event.button) {
            return Flow::Cancel;
        }
        if event.screen.id == "title" && event.button == 0 && ui().title_press(p) {
            return Flow::Cancel;
        }
        if !only_options(event.screen) {
            return Flow::Continue;
        }
        let mut state = ui();
        if state.page == "mods"
            && state.bypass
            && !features::enabled("mod_menu")
            && event.button == 0
            && state.recovery.is_some_and(|rect| rect.contains(p))
        {
            state.bypass = false;
            state.pending.click = true;
            state.pending.refresh = true;
            return Flow::Cancel;
        }
        if !intercept(&state, event.screen) {
            return Flow::Continue;
        }
        if event.button == 0 || event.button == 1 {
            state.press(host, p, event.button == 1);
        } else if event.button == 3 {
            state.curve_extra_button(p);
        }
        Flow::Cancel
    }
    fn screen_mouse_button_released_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut mod_api::ScreenMouseButtonReleasedPreEvent<'_>,
    ) -> Flow {
        if features::enabled("replay_mod") && matches!(self.replay.screen_mouse_button_released_pre(host, event), Flow::Cancel) { return Flow::Cancel; }
        if features::enabled("voice_chat") && matches!(self.voice.screen_mouse_button_released_pre(host, event), Flow::Cancel) { return Flow::Cancel; }
        if features::enabled("zoomify") && matches!(self.zoomify.screen_mouse_button_released_pre(host, event), Flow::Cancel) { return Flow::Cancel; }
        if features::enabled("jei") && matches!(self.jei.screen_mouse_button_released_pre(host, event), Flow::Cancel) { return Flow::Cancel; }
        if worlds::modal(event.screen.id) {
            return Flow::Cancel;
        }
        if statistics::on(event.screen.id) {
            statistics::with(|v| v.dragging = false);
            return Flow::Cancel;
        }
        if !only_options(event.screen) {
            return Flow::Continue;
        }
        let mut state = ui();
        if !intercept(&state, event.screen) {
            return Flow::Continue;
        }
        state.release(event.screen.mouse);
        Flow::Cancel
    }
    fn screen_mouse_dragged_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut mod_api::ScreenMouseDraggedPreEvent<'_>,
    ) -> Flow {
        if features::enabled("replay_mod") && matches!(self.replay.screen_mouse_dragged_pre(host, event), Flow::Cancel) { return Flow::Cancel; }
        if features::enabled("voice_chat") && matches!(self.voice.screen_mouse_dragged_pre(host, event), Flow::Cancel) { return Flow::Cancel; }
        if features::enabled("zoomify") && matches!(self.zoomify.screen_mouse_dragged_pre(host, event), Flow::Cancel) { return Flow::Cancel; }
        if worlds::modal(event.screen.id) {
            return Flow::Cancel;
        }
        if statistics::on(event.screen.id) {
            statistics::with(|v| v.drag(event.screen.mouse));
            return Flow::Cancel;
        }
        if !only_options(event.screen) {
            return Flow::Continue;
        }
        let mut state = ui();
        if !intercept(&state, event.screen) {
            return Flow::Continue;
        }
        state.drag_to(event.screen.mouse);
        Flow::Cancel
    }
    fn screen_mouse_scrolled_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut mod_api::ScreenMouseScrolledPreEvent<'_>,
    ) -> Flow {
        if features::enabled("replay_mod") && matches!(self.replay.screen_mouse_scrolled_pre(host, event), Flow::Cancel) { return Flow::Cancel; }
        if features::enabled("voice_chat") && matches!(self.voice.screen_mouse_scrolled_pre(host, event), Flow::Cancel) { return Flow::Cancel; }
        if features::enabled("zoomify") && matches!(self.zoomify.screen_mouse_scrolled_pre(host, event), Flow::Cancel) { return Flow::Cancel; }
        if features::enabled("jei") && matches!(self.jei.screen_mouse_scrolled_pre(host, event), Flow::Cancel) { return Flow::Cancel; }
        if worlds::modal(event.screen.id) {
            return Flow::Cancel;
        }
        if statistics::on(event.screen.id) {
            statistics::with(|v| v.scroll(event.scroll[1] as f32));
            return Flow::Cancel;
        }
        if !only_options(event.screen) {
            return Flow::Continue;
        }
        let mut state = ui();
        if !intercept(&state, event.screen) {
            return Flow::Continue;
        }
        state.wheel(
            event.screen.mouse,
            event.scroll[1],
            event.modifiers & 1 != 0,
        );
        Flow::Cancel
    }
    fn screen_char_typed_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut mod_api::ScreenCharTypedPreEvent<'_>,
    ) -> Flow {
        if features::enabled("voice_chat") && matches!(self.voice.screen_char_typed_pre(host, event), Flow::Cancel) { return Flow::Cancel; }
        if features::enabled("zoomify") && matches!(self.zoomify.screen_char_typed_pre(host, event), Flow::Cancel) { return Flow::Cancel; }
        if features::enabled("jei") && matches!(self.jei.screen_char_typed_pre(host, event), Flow::Cancel) { return Flow::Cancel; }
        if worlds::modal(event.screen.id) {
            return Flow::Cancel;
        }
        let typing = platform::edit_flags(event.modifiers) & 6 == 0;
        if statistics::on(event.screen.id) && typing {
            statistics::with(|v| v.type_char(event.c));
            return Flow::Cancel;
        }
        if !only_options(event.screen) {
            return Flow::Continue;
        }
        let mut state = ui();
        if !intercept(&state, event.screen) {
            return Flow::Continue;
        }
        if state.page != "reset_keys"
            && !event.c.is_control()
            && state.query.len() < 110
            && typing
        {
            state.typed(event.c);
        }
        Flow::Cancel
    }
    fn screen_key_pressed_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut mod_api::ScreenKeyPressedPreEvent<'_>,
    ) -> Flow {
        if features::enabled("replay_mod") && matches!(self.replay.screen_key_pressed_pre(host, event), Flow::Cancel) { return Flow::Cancel; }
        if features::enabled("voice_chat") && matches!(self.voice.screen_key_pressed_pre(host, event), Flow::Cancel) { return Flow::Cancel; }
        if features::enabled("zoomify") && matches!(self.zoomify.screen_key_pressed_pre(host, event), Flow::Cancel) { return Flow::Cancel; }
        if features::enabled("jei") && matches!(self.jei.screen_key_pressed_pre(host, event), Flow::Cancel) { return Flow::Cancel; }
        let flags = platform::edit_flags(event.modifiers);
        if statistics::on(event.screen.id)
            && statistics::with(|v| v.key(event.key, flags & 2 != 0))
        {
            return Flow::Cancel;
        }
        if worlds::on_list(event.screen.id) && worlds::key(event.key) {
            return Flow::Cancel;
        }
        if !only_options(event.screen) {
            return Flow::Continue;
        }
        let mut state = ui();
        if !intercept(&state, event.screen) {
            return Flow::Continue;
        }
        state.key(host, event.key, flags);
        Flow::Cancel
    }
    fn screen_files_dropped(
        &self,
        _: &dyn ClientHost,
        event: &mut mod_api::ScreenFilesDroppedEvent<'_>,
    ) {
        if only_options(event.screen) {
            let mut state = ui();
            if state.page == "iris" && !state.bypass {
                state.pending.shader_drops.extend_from_slice(event.paths);
                state.pending.refresh = true;
            }
        }
    }
    fn screen_widgets(&self, _: &dyn ClientHost, event: &mut mod_api::ScreenWidgetsEvent<'_>) {
        if event.screen.id == "paused"
            && features::enabled("mod_menu")
            && let Some(rect) = ui().pause_button
        {
            event.widgets.push(mod_api::ScreenWidget::button(
                "sodium_options_mods",
                mod_api::Text::literal(""),
                rect,
            ));
        }
    }
    fn screen_widget_click(
        &self,
        _: &dyn ClientHost,
        event: &mut mod_api::ScreenWidgetClickEvent<'_>,
    ) -> Option<bool> {
        if event.owner == ID && event.id == "sodium_options_mods" {
            OPEN_MODS.store(true, Ordering::Relaxed);
            Some(true)
        } else {
            None
        }
    }
    fn register_client_commands(&self, host: &mut dyn mod_api::ClientHost, event: &mut mod_api::RegisterClientCommandsEvent<'_>) {
        self.replay.register_client_commands(host, event);
        self.voice.register_client_commands(host, event);
        self.zoomify.register_client_commands(host, event);
    }
    fn command(&self, host: &mut dyn mod_api::ClientHost, event: &mut mod_api::CommandEvent<'_>) -> Flow {
        if features::enabled("replay_mod") && matches!(self.replay.command(host, event), Flow::Cancel) { return Flow::Cancel; }
        if features::enabled("voice_chat") && matches!(self.voice.command(host, event), Flow::Cancel) { return Flow::Cancel; }
        if features::enabled("zoomify") && matches!(self.zoomify.command(host, event), Flow::Cancel) { return Flow::Cancel; }
        if features::enabled("falling_leaves") && matches!(self.leaves.command(host, event), Flow::Cancel) { return Flow::Cancel; }
        Flow::Continue
    }
    fn client_tick_pre(&self, host: &mut dyn mod_api::ClientHost, event: &mut mod_api::ClientTickPreEvent) {
        self.replay.client_tick_pre(host, event);
        if features::enabled("voice_chat") {
            self.voice_running.store(true, Ordering::Relaxed);
            self.voice.client_tick_pre(host, event);
        } else if self.voice_running.swap(false, Ordering::Relaxed) {
            self.voice.disconnect(host);
        }
        if features::enabled("falling_leaves") { self.leaves.client_tick_pre(host, event); }
    }
    fn replay_opened(&self, host: &mut dyn mod_api::ClientHost, event: &mut mod_api::ReplayOpenedEvent<'_>) {
        if features::enabled("replay_mod") { self.replay.replay_opened(host, event); }
    }
    fn replay_advanced(&self, host: &mut dyn mod_api::ClientHost, event: &mut mod_api::ReplayAdvancedEvent) {
        if features::enabled("replay_mod") { self.replay.replay_advanced(host, event); }
    }
    fn sky_environment(&self, host: &dyn mod_api::ClientHost, event: &mut mod_api::SkyEnvironmentEvent) {
        if features::enabled("replay_mod") { self.replay.sky_environment(host, event); }
    }
    fn replay_open_failed(&self, host: &mut dyn mod_api::ClientHost, event: &mut mod_api::ReplayOpenFailedEvent<'_>) {
        if features::enabled("replay_mod") { self.replay.replay_open_failed(host, event); }
    }
    fn replay_closed(&self, host: &mut dyn mod_api::ClientHost, event: &mut mod_api::ReplayClosedEvent<'_>) {
        self.replay.replay_closed(host, event);
    }
    fn screen_transparent_background(&self, host: &dyn mod_api::ClientHost, event: &mut mod_api::ScreenTransparentBackgroundEvent<'_>) -> Flow {
        if features::enabled("replay_mod") && matches!(self.replay.screen_transparent_background(host, event), Flow::Cancel) { return Flow::Cancel; }
        Flow::Continue
    }
    fn camera_pose(&self, host: &dyn mod_api::ClientHost, event: &mut mod_api::CameraPoseEvent<'_>) {
        if features::enabled("replay_mod") { self.replay.camera_pose(host, event); }
        if features::enabled("freecam") { self.freecam.camera_pose(host, event); }
    }
    fn camera_roll(&self, host: &dyn mod_api::ClientHost, event: &mut mod_api::CameraRollEvent) {
        if features::enabled("replay_mod") { self.replay.camera_roll(host, event); }
    }
    fn compute_fov(&self, host: &dyn mod_api::ClientHost, event: &mut mod_api::ComputeFovEvent) {
        if features::enabled("replay_mod") { self.replay.compute_fov(host, event); }
    }
    fn render_hand(&self, host: &dyn mod_api::ClientHost, event: &mut mod_api::RenderHandEvent<'_, '_>) -> Flow {
        if features::enabled("replay_mod") && matches!(self.replay.render_hand(host, event), Flow::Cancel) { return Flow::Cancel; }
        Flow::Continue
    }
    fn camera_detached(&self, host: &dyn mod_api::ClientHost, event: &mut mod_api::CameraDetachedEvent) -> Option<bool> {
        if features::enabled("replay_mod") { return self.replay.camera_detached(host, event); }
        None
    }
    fn player_turn(&self, host: &dyn mod_api::ClientHost, event: &mut mod_api::PlayerTurnEvent) -> Flow {
        if features::enabled("replay_mod") && matches!(self.replay.player_turn(host, event), Flow::Cancel) { return Flow::Cancel; }
        Flow::Continue
    }
    fn submit_custom_geometry(&self, host: &dyn mod_api::ClientHost, event: &mut mod_api::SubmitCustomGeometryEvent<'_>) {
        acoustics::draw_debug(event);
        if features::enabled("replay_mod") { self.replay.submit_custom_geometry(host, event); }
    }
    fn register_gui_layers(&self, host: &mod_api::RegistrationContext, event: &mut mod_api::RegisterGuiLayersEvent<'_>) {
        self.voice.register_gui_layers(host, event);
    }
    fn client_packet(&self, host: &mut dyn mod_api::ClientHost, event: &mut mod_api::ClientPacketEvent<'_>) {
        if features::enabled("voice_chat") { self.voice.client_packet(host, event); }
    }
    fn client_stopping(&self, host: &mut dyn mod_api::ClientHost, event: &mut mod_api::ClientStoppingEvent) {
        if features::enabled("voice_chat") { self.voice.client_stopping(host, event); }
    }
    fn setting_changed(&self, host: &mut dyn mod_api::ClientHost, event: &mut mod_api::SettingChangedEvent<'_>) {
        if features::enabled("voice_chat") { self.voice.setting_changed(host, event); }
        self.leaves.setting_changed(host, event);
    }
    fn input_key(&self, host: &mut dyn mod_api::ClientHost, event: &mut mod_api::InputKeyEvent<'_>) {
        if features::enabled("voice_chat") { self.voice.input_key(host, event); }
    }
    fn mouse_button_post(&self, host: &mut dyn mod_api::ClientHost, event: &mut mod_api::MouseButtonPostEvent) {
        if features::enabled("voice_chat") { self.voice.mouse_button_post(host, event); }
    }
    fn render_gui_post(&self, host: &dyn mod_api::ClientHost, event: &mut mod_api::RenderGuiPostEvent<'_>) {
        if features::enabled("voice_chat") { self.voice.render_gui_post(host, event); }
    }
    fn gui_layer_draw(&self, host: &dyn mod_api::ClientHost, event: &mut mod_api::GuiLayerDrawEvent<'_>) {
        if features::enabled("voice_chat") { self.voice.gui_layer_draw(host, event); }
    }
    fn render_frame_post(&self, host: &mut dyn mod_api::ClientHost, event: &mut mod_api::RenderFramePostEvent) {
        armor::end_frame();
        if features::enabled("zoomify") { self.zoomify.render_frame_post(host, event); }
    }
    fn screen_closing(&self, host: &dyn mod_api::ClientHost, event: &mut mod_api::ScreenClosingEvent<'_>) {
        if features::enabled("zoomify") { self.zoomify.screen_closing(host, event); }
        self.jei.screen_closing(host, event);
    }
    fn movement_input(&self, host: &dyn mod_api::ClientHost, event: &mut mod_api::MovementInputEvent) {
        if features::enabled("freecam") { self.freecam.movement_input(host, event); }
    }
    fn mouse_scrolling(&self, host: &mut dyn mod_api::ClientHost, event: &mut mod_api::MouseScrollingEvent) -> Flow {
        if features::enabled("freecam") && matches!(self.freecam.mouse_scrolling(host, event), Flow::Cancel) { return Flow::Cancel; }
        Flow::Continue
    }
    fn client_chunk_load(&self, host: &mut dyn mod_api::ClientHost, event: &mut mod_api::ClientChunkLoadEvent<'_>) {
        self.bobby.client_chunk_load(host, event);
    }
    fn client_chat_received(&self, host: &mut dyn mod_api::ClientHost, event: &mut mod_api::ClientChatReceivedEvent<'_>) -> Flow {
        if chat_heads::active() && !event.overlay {
            if event.system && features::enabled("head_system") && features::enabled("head_aliases")
                && let Ok(text) = host.text_string(event.message)
                && let Some((nick, real)) = chat_heads::alias_line(&text)
                && let Some(roster) = host.client_session().client_player_infos()
            {
                chat_heads::remember(nick, real, roster.iter().map(|info| {
                    (info.player.name.as_str(), info.player.uuid)
                }));
            }
            let line = if event.system || event.sender == 0 { None } else { host.text_string(event.message).ok() };
            chat_heads::received(line.as_deref(), event.sender);
        }
        Flow::Continue
    }
    fn client_level_unload(&self, host: &mut dyn mod_api::ClientHost, event: &mut mod_api::ClientLevelUnloadEvent<'_>) {
        freecam::exit(host);
        armor::clear();
        capes::online::clear();
        acoustics::clear();
        self.bobby.client_level_unload(host, event);
    }
    fn client_disconnecting(&self, host: &dyn mod_api::ClientHost, event: &mut mod_api::ClientDisconnectingEvent) {
        chat_heads::clear();
        if self.voice_running.swap(false, Ordering::Relaxed) {
            self.voice.stop_session(host);
        }
        self.jei.client_disconnecting(host, event);
    }
    fn client_http_response(&self, _: &mut dyn ClientHost, event: &mut mod_api::ClientHttpResponseEvent<'_>) {
        if event.token == 0x43415045 {
            capes::online::response(event.ticket, event.outcome);
        }
    }
    fn client_resources_reloaded(&self, host: &mut dyn mod_api::ClientHost, event: &mut mod_api::ClientResourcesReloadedEvent) {
        capes::online::refresh();
        self.jei.client_resources_reloaded(host, event);
    }
    fn recipes_received(&self, host: &mut dyn mod_api::ClientHost, event: &mut mod_api::RecipesReceivedEvent<'_>) {
        self.jei.recipes_received(host, event);
    }
    fn datapack_sync(&self, host: &mut dyn mod_api::ServerHost, event: &mut mod_api::DatapackSyncEvent<'_>) {
        self.jei.datapack_sync(host, event);
    }
    fn register_commands(&self, host: &mut dyn mod_api::ServerHost, event: &mut mod_api::RegisterCommandsEvent<'_>) {
        self.jei.register_commands(host, event);
        self.leaves.register_commands(host, event);
    }
    fn run_mod_command(&self, host: &mut dyn mod_api::ServerHost, event: &mut mod_api::RunModCommandEvent<'_>) -> Flow {
        if features::enabled("jei") && matches!(self.jei.run_mod_command(host, event), Flow::Cancel) { return Flow::Cancel; }
        if features::enabled("falling_leaves") && matches!(self.leaves.run_mod_command(host, event), Flow::Cancel) { return Flow::Cancel; }
        Flow::Continue
    }
    fn register_configs(&self, host: mod_api::HostSide, event: &mut mod_api::RegisterConfigsEvent<'_>) {
        self.leaves.register_configs(host, event);
    }
    fn config_loading(&self, host: mod_api::HostSide, event: &mut mod_api::ConfigLoadingEvent<'_>) {
        self.leaves.config_loading(host, event);
    }
    fn config_reloading(&self, host: mod_api::HostSide, event: &mut mod_api::ConfigReloadingEvent<'_>) {
        self.leaves.config_reloading(host, event);
    }
    fn register_particle_providers(&self, host: &mod_api::RegistrationContext, event: &mut mod_api::RegisterParticleProvidersEvent<'_>) {
        self.leaves.register_particle_providers(host, event);
    }
    fn block_animate_tick(&self, host: &mut dyn mod_api::ClientHost, event: &mut mod_api::BlockAnimateTickEvent<'_>) {
        if features::enabled("falling_leaves") { self.leaves.block_animate_tick(host, event); }
    }
    fn client_player_destroyed_block(&self, host: &mut dyn mod_api::ClientHost, event: &mut mod_api::ClientPlayerDestroyedBlockEvent) {
        if features::enabled("falling_leaves") { self.leaves.client_player_destroyed_block(host, event); }
    }
}
