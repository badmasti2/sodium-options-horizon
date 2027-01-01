//! Sodium-style settings on the released Horizon client.
mod appleskin;
pub mod better_f3;
mod catalog;
pub mod features;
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
struct Mod;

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

pub fn stage_entity_rules(publish: impl FnOnce() + Send + 'static) {
    NEXT_RULES.set(Some(<dyn mod_api::ReloadApply>::new(publish)));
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
        stage_entity_rules(move || { value.store(n, Ordering::Relaxed); });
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

    fn client_tick_post(&self, host: &mut dyn ClientHost, _: &mut mod_api::ClientTickPostEvent) {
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
    fn gui_layer_post(&self, host: &dyn ClientHost, event: &mut mod_api::GuiLayerPostEvent<'_>) {
        if event.layer == "minecraft:player_health" {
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
    fn server_stopped(&self, _: &mut dyn mod_api::ServerHost, _: &mut mod_api::ServerStoppedEvent) {
        soul::clear();
    }
    fn register(&self, registrar: &mut dyn Registrar, context: &RegistrationContext) {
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
            if features::enabled("reload_track") {
                event.draw.fill([x, y, width, height], 0x88000000);
            }
            let color = [0xffffffff, 0xff94e4d3, 0xffffcc55, 0xff66aaff, 0xffce8dff]
                [features::number("reload_color") as usize];
            event
                .draw
                .fill([x, y, width * event.progress.clamp(0., 1.), height], color);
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
        _: &dyn ClientHost,
        event: &mut mod_api::ScreenRenderPostEvent<'_>,
    ) {
        worlds::indicator(event.draw);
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
        }
        Flow::Cancel
    }
    fn screen_mouse_button_released_pre(
        &self,
        _: &dyn ClientHost,
        event: &mut mod_api::ScreenMouseButtonReleasedPreEvent<'_>,
    ) -> Flow {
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
        _: &dyn ClientHost,
        event: &mut mod_api::ScreenMouseDraggedPreEvent<'_>,
    ) -> Flow {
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
        _: &dyn ClientHost,
        event: &mut mod_api::ScreenMouseScrolledPreEvent<'_>,
    ) -> Flow {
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
        _: &dyn ClientHost,
        event: &mut mod_api::ScreenCharTypedPreEvent<'_>,
    ) -> Flow {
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
}
