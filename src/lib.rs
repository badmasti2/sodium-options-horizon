//! Sodium-style settings on the released Horizon client.
mod appleskin;
mod catalog;
pub mod features;
mod menu;
mod metadata;
use menu::Menu;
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

#[mod_api::horizon_mod]
impl Hooks for Mod {
    fn item_model_property(
        &self,
        host: &dyn ClientHost,
        event: &mut mod_api::ItemModelPropertyEvent<'_>,
    ) {
        if event.property == "sodium_options:eating" {
            event.value = host.setting_bool("eating").unwrap_or(true);
        }
    }
    fn gui_layer_post(&self, host: &dyn ClientHost, event: &mut mod_api::GuiLayerPostEvent<'_>) {
        if event.layer == "minecraft:player_health" {
            appleskin::gui_layer_post(host, event);
        }
    }
    fn item_tooltip(&self, host: &dyn ClientHost, event: &mut mod_api::ItemTooltipEvent<'_>) {
        appleskin::item_tooltip(host, event);
    }
    fn register(&self, registrar: &mut dyn Registrar, _: &RegistrationContext) {
        for (name, on) in PREFS
            .iter()
            .copied()
            .chain(features::KEYS.iter().map(|&k| (k, true)))
        {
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
            let width = (w - 12.).clamp(1., 100.);
            event
                .draw
                .fill([w - width - 6., h - 8., width, 2.], 0x88000000);
            event.draw.fill(
                [
                    w - width - 6.,
                    h - 8.,
                    width * event.progress.clamp(0., 1.),
                    2.,
                ],
                0xffffffff,
            );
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
            for &k in features::KEYS {
                let value = host.setting_bool(k).unwrap_or(true);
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
        features::update("reduced", host.setting_bool("reduced").unwrap_or(false));
        for &key in features::KEYS {
            features::update(key, host.setting_bool(key).unwrap_or(true));
        }
        if event.screen.id == "title" {
            let mut state = ui();
            state.title_row = None;
            let children = &mut event.children;
            if let Some(mods) = children.iter().find(|c| c.id == "mods")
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
        if event.screen.id == "title" {
            ui().title_buttons(event.draw, event.screen.mouse);
        } else if event.screen.id == "paused" {
            ui().pause_icon(event.draw, event.screen.mouse);
        }
    }
    fn screen_mouse_button_pressed_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut mod_api::ScreenMouseButtonPressedPreEvent<'_>,
    ) -> Flow {
        let p = event.screen.mouse;
        if event.screen.id == "title" && event.button == 0 && ui().title_press(p) {
            return Flow::Cancel;
        }
        if !only_options(event.screen) {
            return Flow::Continue;
        }
        let mut state = ui();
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
            && event.modifiers & 6 == 0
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
        if !only_options(event.screen) {
            return Flow::Continue;
        }
        let mut state = ui();
        if !intercept(&state, event.screen) {
            return Flow::Continue;
        }
        state.key(host, event.key, event.modifiers);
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
