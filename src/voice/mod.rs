//! Horizon Voice Chat: the game's side of [`voicechat_engine`]. The hooks here
//! hand the engine the server's voice chat payloads, the keys and where the
//! players are, and draw and keep what it gives back.
use crate::ID;
use mod_api::{
    self, ClientHost, ClientPacketEvent, ClientStoppingEvent, ClientTickPreEvent, Command, CommandEvent, ConfigFileError,
    ConfigPath, Corner, EntityRef, EntityTypeKey, Flow, GuiLayer, GuiLayerDrawEvent, GuiLayerPlacement, Hooks, Identifier,
    InputKeyEvent, KeyConflictContext, KeyRegistration, MouseButtonPostEvent, RegisterClientCommandsEvent, RegisterGuiLayersEvent,
    Registrar, RegistrationContext, RenderGuiPostEvent, ScreenCharTypedPreEvent, ScreenKeyPressedPreEvent,
    ScreenMouseButtonPressedPreEvent, ScreenMouseScrolledPreEvent, ScreenRenderPostEvent, SendPacketError, ServerboundPlayPacket,
    SettingChangedEvent, SettingSpec, Text,
};
use std::path::Path;
use std::sync::{Mutex, MutexGuard, OnceLock, PoisonError};
use voicechat_engine as vc;

const HUD_LAYER: &str = "voicechat:hud";
const LABELS_LAYER: &str = "voicechat:labels";
/// The protocol version each server answered with, for Automatic.
const SERVERS_FILE: &str = "sodium_options/voicechat/servers.txt";

/// Players are looked for this far around, farther than a server shows them.
const REACH: f64 = 1024.0;
/// Ticks between looks for new players; the known ones are followed each tick.
const LOOK_EVERY: u8 = 5;

const UI_FILE: &str = "sodium_options/voicechat/preferences.json";
#[derive(serde::Serialize, serde::Deserialize)]
struct Saved {
    devices: [String; 2],
    width: u8,
    group_hud: bool,
    volumes: std::collections::BTreeMap<String, u32>,
}
impl From<Saved> for vc::Preferences {
    fn from(s: Saved) -> Self {
        Self {
            devices: s.devices,
            width: s.width.min(2),
            group_hud: s.group_hud,
            volumes: s.volumes.into_iter().filter_map(|(k, n)| Some((u128::from_str_radix(&k, 16).ok()?, n.min(400)))).collect(),
        }
    }
}
impl From<vc::Preferences> for Saved {
    fn from(p: vc::Preferences) -> Self {
        Self {
            devices: p.devices,
            width: p.width,
            group_hud: p.group_hud,
            volumes: p.volumes.into_iter().map(|(id, n)| (format!("{id:032x}"), n)).collect(),
        }
    }
}
fn click(host: &dyn ClientHost) {
    if vc::menu_clicked() {
        host.play_local_sound(&mod_api::SoundPlay::ui("minecraft:ui.button.click"), 0);
    }
}
fn render(host: &dyn ClientHost, draw: &mut dyn mod_api::DrawContext, mouse: [f32; 2]) {
    use vc::ui::Draw;
    vc::menu_outside(host.client_session().client_level().is_none());
    let keys = vec![("Push to talk".to_string(), binding(host, vc::KEY_PTT))];
    let drawn = vc::menu_draw(draw.size(), mouse, &|text| draw.text_width(text), keys);
    for part in drawn {
        match part {
            Draw::Fill(rect, argb) => draw.fill(rect, argb),
            Draw::Text(text, at, rgb, shadow) => draw.text(&text, at, 0xff000000 | rgb, shadow),
            Draw::Scaled(text, at, scale) => draw.text_scaled(&text, at, 0xffffffff, false, scale),
            Draw::Widget(name, rect) => draw.gui_nine_slice(&format!("gui/sprites/widget/{name}"), rect, 0xffffffff),
            Draw::Texture(name, src, dst) => {
                draw.sprite(&format!("voicechat:{name}"), src, dst, None);
            }
            Draw::Face(uuid, [x, y, size, _]) => {
                let _ = draw.gui_paint(&[mod_api::client::hud_layout::GuiDraw::PlayerFace {
                    uuid,
                    x: x as i32,
                    y: y as i32,
                    size: size as i32,
                    hat: true,
                    flip: false,
                    color: 0xffffffff,
                }]);
            }
            Draw::Tip(t, at) => {
                let limit = (draw.size()[0] - 30.).clamp(80., 170.);
                let mut lines = Vec::new();
                for part in t.lines().take(12) {
                    let mut line = String::new();
                    for word in part.split_whitespace() {
                        if !line.is_empty() && draw.text_width(&format!("{line} {word}")) > limit {
                            lines.push(Text::literal(std::mem::take(&mut line)));
                        }
                        if !line.is_empty() {
                            line.push(' ')
                        }
                        line.push_str(word);
                    }
                    lines.push(Text::literal(line));
                }
                let _ = draw.gui_tooltip(&lines, at);
            }
            Draw::Clip(r) => {
                let _ = draw.push_clip(r);
            }
            Draw::EndClip => {
                let _ = draw.pop_clip();
            }
        }
    }
}

fn draw_hud(host: &dyn ClientHost, d: &mut dyn mod_api::DrawContext) {
    use crate::features::{enabled, number};
    use mod_api::client::hud_layout::GuiDraw;
    let hud = vc::overlay(enabled("voice_own"), enabled("voice_names"));
    let [w, h] = d.size();
    let anchor = |value: i32, max: f32, size: f32| if value < 0 { max + value as f32 - size } else { value as f32 };
    if let Some(icon) = hud.icon
        && enabled("voice_status")
    {
        let size = 16. * number("voice_size") as f32 / 100.;
        let x = anchor(number("voice_status_x"), w, size);
        let y = anchor(number("voice_status_y"), h, size);
        d.sprite(&format!("voicechat:{icon}"), [0., 0., 16., 16.], [x, y, size, size], None);
    }
    if !hud.members.is_empty() {
        let scale = number("voice_group_size") as f32 / 100.;
        let size = 10. * scale;
        let x = number("voice_group_x");
        let y = number("voice_group_y");
        let vertical = number("voice_axis") == 0;
        for (i, (id, talking, disabled)) in hud.members.into_iter().enumerate() {
            let dist = 11. * scale * i as f32;
            let a = anchor(x, w, size)
                + if vertical {
                    0.
                } else if x < 0 {
                    -dist
                } else {
                    dist
                };
            let b = anchor(y, h, size)
                + if !vertical {
                    0.
                } else if y < 0 {
                    -dist
                } else {
                    dist
                };
            if a >= w || b >= h || a + size <= 0. || b + size <= 0. {
                continue;
            }
            if talking && !disabled {
                d.sprite("voicechat:talk_outline", [0., 0., 10., 10.], [a, b, size, size], None);
            }
            let left = (a + scale).round();
            let top = (b + scale).round();
            let side = (8. * scale).round().max(1.);
            let _ = d.gui_paint(&[GuiDraw::PlayerFace {
                uuid: id,
                x: left as i32,
                y: top as i32,
                size: side as i32,
                hat: true,
                flip: false,
                color: 0xffffffff,
            }]);
            if disabled {
                d.sprite("voicechat:speaker_small_off", [0., 0., 16., 16.], [left, top, side, side], None);
            }
        }
    }
    if !hud.speakers.is_empty()
        && let Some(camera) = host.camera()
    {
        for (mut eye, icon) in hud.speakers {
            let d2 = eye.iter().zip(camera.position).map(|(a, b)| (a - b).powi(2)).sum::<f64>();
            if d2 > vc::labels::RANGE.powi(2) {
                continue;
            }
            eye[1] += 0.63;
            if let Some([u, v, _]) = host.project(eye) {
                d.sprite(
                    &format!("voicechat:{icon}"),
                    [0., 0., 16., 16.],
                    [((1. + u) * w * 0.5).round() - 5., ((1. - v) * h * 0.5).round() - 5., 10., 10.],
                    None,
                );
            }
        }
    }
}

fn settings() -> Vec<SettingSpec> {
    let choice = |key: &str, options: &[&str]| {
        let options: Vec<String> = options.iter().map(|o| format!("voicechat.setting.{key}.{o}")).collect();
        SettingSpec::choice(key, format!("voicechat.setting.{key}"), options, 0)
    };
    let toggle = |key: &str, on: bool| SettingSpec::toggle(key, format!("voicechat.setting.{key}"), on);
    let range = |key: &str, [min, max, step]: [f64; 3], default: f64| {
        SettingSpec::range(key, format!("voicechat.setting.{key}"), min, max, step, default)
    };
    let d = vc::Settings::default();
    let all = vec![
        choice("mode", &["ptt", "voice"]),
        toggle("muted", d.muted),
        toggle("disabled", d.disabled),
        range("volume", [0.0, 300.0, 1.0], d.volume.into()),
        range("mic_gain", [1.0, 1585.0, 1.0], d.mic_gain.into()),
        range("threshold", [-127.0, 0.0, 1.0], d.threshold.into()),
        choice("protocol", &["auto", "2_6", "2_7"]),
        toggle("hud", d.hud),
        toggle("group_labels", d.group_labels),
    ];
    all.into_iter()
        .map(|spec| {
            let tooltip = format!("{}.tooltip", spec.label);
            spec.tooltip(tooltip)
        })
        .collect()
}

/// `/vc`'s usages, for the chat box to colour and complete.
const USAGES: [&str; 21] = [
    "vc",
    "vc help",
    "vc status",
    "vc mute",
    "vc unmute",
    "vc off",
    "vc on",
    "vc mode ptt",
    "vc mode voice",
    "vc volume <percent:integer>",
    "vc volume <player:word> <percent:integer>",
    "vc gain <percent:integer>",
    "vc threshold <decibels:integer>",
    "vc groups",
    "vc join <group:text>",
    "vc leave",
    "vc create <name:word>",
    "vc create <name:word> normal",
    "vc create <name:word> open",
    "vc create <name:word> isolated",
    "vc create <name:word> <password_and_type:text>",
];

/// The other players the client shows, found every few ticks.
#[derive(Default)]
struct Players {
    known: Vec<(u128, EntityRef)>,
    next_look: u8,
}

#[derive(Default)]
pub(super) struct Mod {
    /// Whether each key of [`vc::HOTKEYS`] was held when last looked at.
    held: Mutex<[bool; vc::HOTKEYS.len()]>,
    players: Mutex<Players>,
    player_kind: OnceLock<EntityTypeKey>,
    loaded: OnceLock<()>,
    /// The status lines for the next frame.
    placed: Mutex<Vec<Placed>>,
}

/// A status line with its place in the corner.
struct Placed {
    line: vc::Line,
    at: [f32; 2],
    width: f32,
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

fn binding(host: &dyn ClientHost, name: &str) -> String {
    host.mod_key(ID, name).map_or_else(String::new, |(key, modifiers)| vc::binding_label(&key, modifiers.bits))
}

fn menu_shown(host: &dyn ClientHost) -> bool {
    crate::panel::Panel::Voice.active(host)
}

fn say(host: &mut dyn ClientHost, line: &str) {
    // Only text nested deeper than any of these lines is refused.
    let _ = host.chat_line(Text::literal(line));
}

/// What 1.x kept beside the settings: a `compat.<server>` file with the version.
fn servers_of_1x(instance: &Path) -> String {
    let Ok(folder) = std::fs::read_dir(instance.join("horizon-mods/.horizon-mod-data").join(vc::ID)) else {
        return String::new();
    };
    folder
        .flatten()
        .filter_map(|file| {
            let name = file.file_name().into_string().ok()?;
            let version = std::fs::read_to_string(file.path()).ok()?;
            Some(format!("{} {}\n", name.strip_prefix("compat.")?, version.trim()))
        })
        .collect()
}

/// Reads what is kept, once, bringing over what 1.x kept elsewhere.
fn load(host: &dyn ClientHost) {
    vc::load(&|key| host.setting(ID, key));
    if let Ok(f) = ConfigPath::new(UI_FILE)
        && let Ok(bytes) = host.config_files().read(&f)
        && let Ok(saved) = serde_json::from_slice::<Saved>(&bytes)
    {
        vc::load_preferences(saved.into());
    }
    let Ok(file) = ConfigPath::new(SERVERS_FILE) else { return };
    match host.config_files().read(&file) {
        Ok(text) => vc::load_servers(&String::from_utf8_lossy(&text)),
        Err(ConfigFileError::NotFound) => {
            let old = servers_of_1x(&host.instance_dir());
            if !old.is_empty() {
                vc::load_servers(&old);
                let _ = host.config_files().write(&file, old.as_bytes());
            }
        }
        Err(_) => {}
    }
}

fn keep(host: &dyn ClientHost, store: Vec<(String, String)>, servers: Option<String>) {
    if let Some(prefs) = vc::pending_preferences()
        && let Ok(file) = ConfigPath::new(UI_FILE)
        && let Ok(bytes) = serde_json::to_vec(&Saved::from(prefs))
    {
        if host.config_files().write(&file, &bytes).is_err() {
            vc::menu_notice("Could not save voice preferences");
        }
    }
    for (key, value) in store {
        host.set_setting(ID, &key, &value);
    }
    if let (Some(text), Ok(file)) = (servers, ConfigPath::new(SERVERS_FILE)) {
        // Only which version to ask first next time is lost with it.
        let _ = host.config_files().write(&file, text.as_bytes());
    }
}

fn custom_payload(channel: &str, data: &[u8]) -> Option<ServerboundPlayPacket> {
    // A plugin channel's name is far below the 128 bytes one VarInt byte counts.
    let len = u8::try_from(channel.len()).ok().filter(|n| *n < 128)?;
    let mut body = Vec::with_capacity(1 + channel.len() + data.len());
    body.push(len);
    body.extend_from_slice(channel.as_bytes());
    body.extend_from_slice(data);
    Some(ServerboundPlayPacket::new(Identifier::parse("minecraft:custom_payload").ok()?, body))
}

/// Sends in order; from the first the connection can't take yet on, they wait
/// for the next tick.
fn send(host: &mut dyn ClientHost, payloads: Vec<(String, Vec<u8>)>) {
    let mut payloads = payloads.into_iter();
    while let Some((channel, data)) = payloads.next() {
        let Some(packet) = custom_payload(&channel, &data) else { continue };
        if let Err(SendPacketError::NotInPlay | SendPacketError::Backpressure) = host.send_packet(packet) {
            vc::unsent([(channel, data)].into_iter().chain(payloads).collect());
            return;
        }
    }
}

impl Mod {
    pub(super) fn disconnect(&self, host: &mut dyn ClientHost) {
        crate::panel::Panel::Voice.close(host);
        self.stop_session(host);
    }

    pub(super) fn stop_session(&self, host: &dyn ClientHost) {
        vc::menu_sync(false);
        *self.players.lock().unwrap() = Players::default();
        let done = vc::tick(None);
        keep(host, done.store, done.servers);
    }

    /// Each other player's eyes.
    fn players(&self, host: &dyn ClientHost, own: EntityRef, eye: [f64; 3]) -> Vec<(u128, [f64; 3])> {
        let mut players = self.players.lock().unwrap();
        if !vc::in_use() {
            *players = Players::default();
            return Vec::new();
        }
        if players.next_look == 0 {
            players.next_look = LOOK_EVERY;
            let level = host.client_session().client_level();
            let kind = self.player_kind.get();
            players.known = level
                .and_then(|level| level.entities_in(host, eye.map(|v| v - REACH), eye.map(|v| v + REACH)))
                .unwrap_or_default()
                .into_iter()
                .filter(|e| *e != own && e.kind(host).as_ref() == kind)
                .filter_map(|e| Some((e.known_uuid(host)?, e)))
                .collect();
        }
        players.next_look -= 1;
        players.known.iter().filter_map(|(id, e)| Some((*id, e.eye_position(host)?))).collect()
    }

    /// The keys' presses and releases since the last look. A press counts only
    /// while playing; letting go always does. A key held through a screen is
    /// no new press when the screen closes.
    fn keys(&self, host: &mut dyn ClientHost) {
        for (i, (name, ..)) in vc::HOTKEYS.iter().enumerate() {
            let Some((key, _)) = host.mod_key(ID, name) else { continue };
            let active = host.is_down(ID, name);
            let held = active || host.is_key_down(&key);
            let before = std::mem::replace(&mut self.held.lock().unwrap()[i], held);
            // Held, but not a press of this mapping (a modifier was missing, a
            // screen was open): it stays unpressed until let go.
            let pressed = held && !before && active;
            if !pressed && !(before && !held) {
                continue;
            }
            let which = match *name {
                vc::KEY_PTT => vc::Key::PushToTalk,
                vc::KEY_WHISPER => vc::Key::Whisper,
                vc::KEY_MUTE => vc::Key::Mute,
                vc::KEY_DISABLE => vc::Key::Disable,
                _ => {
                    if pressed {
                        if !vc::menu_shortcut(name, vc::key_char(&key)) {
                            continue;
                        }
                        if !crate::panel::Panel::Voice.open(host) {
                            vc::menu_sync(false);
                        }
                    }
                    continue;
                }
            };
            if let Some(line) = vc::key(which, pressed) {
                say(host, &line);
            }
        }
    }

    /// The tick's payloads, settings and chat lines, with the server joined.
    fn voice(&self, host: &mut dyn ClientHost) -> vc::Tick {
        let session = host.client_session();
        // Single player and a LAN host's own world have no address, and a
        // connection being configured again has no level.
        let address = session.client_level().and(session.client_server()).and_then(|server| server.address);
        let Some(address) = address else {
            *self.players.lock().unwrap() = Players::default();
            return vc::tick(None);
        };
        let own = host.local_player().map(|player| player.entity());
        let eye = own.and_then(|own| Some((own, own.eye_position(&*host)?)));
        let listener = eye.and_then(|(own, eye)| Some(vc::mix::Listener { eye, yaw: own.rotation(&*host)?[0] }));
        let players = eye.map_or_else(Vec::new, |(own, eye)| self.players(host, own, eye));
        vc::tick(Some(vc::World { address: &address, listener, players }))
    }
}

#[mod_api::horizon_mod]
impl Hooks for Mod {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        for spec in settings() {
            // The specs are checked by a test.
            let _ = r.register_setting(spec);
        }
        for (name, _, default) in vc::HOTKEYS {
            r.register_key_mapping(
                KeyRegistration::new(name, default)
                    .label(&format!("voicechat.key.{name}"))
                    .category("voicechat.keys")
                    .context(KeyConflictContext::InGame),
            );
        }
        let _ = self.player_kind.set(r.entity_type_key("minecraft:player"));
    }

    fn register_gui_layers(&self, _: &RegistrationContext, event: &mut RegisterGuiLayersEvent<'_>) {
        event.layers.push(GuiLayer { id: LABELS_LAYER.into(), placement: GuiLayerPlacement::BelowAll });
        event.layers.push(GuiLayer { id: HUD_LAYER.into(), placement: GuiLayerPlacement::AboveAll });
    }

    fn register_client_commands(&self, _: &mut dyn ClientHost, event: &mut RegisterClientCommandsEvent<'_>) {
        event.commands.extend(USAGES.map(Command::new));
    }

    fn command(&self, host: &mut dyn ClientHost, event: &mut CommandEvent<'_>) -> Flow {
        let Some(lines) = vc::command(event.command) else { return Flow::Continue };
        for line in lines {
            say(host, &line);
        }
        Flow::Cancel
    }

    fn client_packet(&self, _: &mut dyn ClientHost, event: &mut ClientPacketEvent<'_>) {
        if let Some(payload) = &event.packet.custom_payload {
            vc::payload(&payload.channel, &payload.data);
        }
    }

    fn client_tick_pre(&self, host: &mut dyn ClientHost, _: &mut ClientTickPreEvent) {
        self.loaded.get_or_init(|| load(host));
        if let Some(key) = vc::menu_binding()
            && !host.set_keybind(ID, vc::KEY_PTT, &key, 0)
        {
            vc::menu_notice("Could not save this key binding")
        }
        if vc::menu_take_close() {
            crate::panel::Panel::Voice.close(host);
        }
        vc::menu_sync(menu_shown(host));
        self.keys(host);
        let done = self.voice(host);
        send(host, done.payloads);
        keep(host, done.store, done.servers);
        for line in done.chat {
            say(host, &line);
        }
    }

    fn client_stopping(&self, host: &mut dyn ClientHost, _: &mut ClientStoppingEvent) {
        self.disconnect(host);
    }

    fn setting_changed(&self, host: &mut dyn ClientHost, _: &mut SettingChangedEvent<'_>) {
        if crate::features::enabled("voice_chat") {
            vc::load(&|key| host.setting(ID, key));
        }
    }

    // Beside the tick's look, so talking starts with the key and not up to a tick later.
    fn input_key(&self, host: &mut dyn ClientHost, _: &mut InputKeyEvent<'_>) {
        self.keys(host);
    }

    fn mouse_button_post(&self, host: &mut dyn ClientHost, _: &mut MouseButtonPostEvent) {
        self.keys(host);
    }

    /// Takes the status lines' places in the corner, below what other mods put there. The layer
    /// draws them on the next frame, as only this hook has the corners.
    fn render_gui_post(&self, host: &dyn ClientHost, event: &mut RenderGuiPostEvent<'_>) {
        let lines = if host.native_corner_shown(Corner::TopLeft) { vc::faults() } else { Vec::new() };
        *lock(&self.placed) = lines
            .into_iter()
            .map(|line| {
                let width = event.draw.text_width(&line.text) + 4.0;
                let (x, y) = event.corners.place(Corner::TopLeft, width, 12.0);
                Placed { line, at: [x, y], width }
            })
            .collect();
    }

    fn gui_layer_draw(&self, host: &dyn ClientHost, event: &mut GuiLayerDrawEvent<'_>) {
        let draw = &mut *event.draw;
        match event.layer {
            LABELS_LAYER => {
                let Some(view) = host.camera() else { return };
                let project = |at: [f64; 3]| host.project(at).map(|[x, y, _]| [x, y]);
                let camera = vc::labels::Camera { pos: view.position, project: &project };
                for label in vc::group_labels(&camera, draw.size()) {
                    let w = draw.text_width(&label.text) + 4.0;
                    let [x, y] = [label.at[0] - w / 2.0, label.at[1] - 6.0];
                    draw.fill([x, y, w, 12.0], 0x6000_0000);
                    draw.text(&label.text, [x + 2.0, y + 2.0], 0xFF00_0000 | label.rgb, true);
                }
            }
            HUD_LAYER => {
                draw_hud(host, draw);
                for Placed { line, at: [x, y], width } in std::mem::take(&mut *lock(&self.placed)) {
                    draw.fill([x, y, width, 12.0], 0x9000_0000);
                    draw.text(&line.text, [x + 2.0, y + 2.0], 0xFF00_0000 | line.rgb, true);
                }
            }
            _ => {}
        }
    }

    fn screen_render_post(&self, host: &dyn ClientHost, event: &mut ScreenRenderPostEvent<'_>) {
        if !menu_shown(host) {
            return;
        }
        render(host, &mut *event.draw, event.screen.mouse)
    }

    fn screen_mouse_dragged_pre(&self, host: &dyn ClientHost, event: &mut mod_api::ScreenMouseDraggedPreEvent<'_>) -> Flow {
        if !menu_shown(host) {
            return Flow::Continue;
        }
        vc::menu_drag(event.screen.mouse);
        Flow::Cancel
    }
    fn screen_mouse_button_released_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut mod_api::ScreenMouseButtonReleasedPreEvent<'_>,
    ) -> Flow {
        if !menu_shown(host) {
            return Flow::Continue;
        }
        if event.button == 0 {
            vc::menu_release();
            click(host)
        }
        Flow::Cancel
    }

    fn screen_mouse_button_pressed_pre(&self, host: &dyn ClientHost, event: &mut ScreenMouseButtonPressedPreEvent<'_>) -> Flow {
        if !menu_shown(host) {
            return Flow::Continue;
        }
        vc::menu_pointer(event.screen.mouse, event.button as i32);
        click(host);
        Flow::Cancel
    }

    fn screen_mouse_scrolled_pre(&self, host: &dyn ClientHost, event: &mut ScreenMouseScrolledPreEvent<'_>) -> Flow {
        if !menu_shown(host) {
            return Flow::Continue;
        }
        vc::menu_scroll(event.scroll[1]);
        Flow::Cancel
    }

    fn screen_key_pressed_pre(&self, host: &dyn ClientHost, event: &mut ScreenKeyPressedPreEvent<'_>) -> Flow {
        if !menu_shown(host) {
            return Flow::Continue;
        }
        if event.modifiers & 2 != 0 {
            let pasted = if event.key == "key.keyboard.v" { host.clipboard_text() } else { None };
            if vc::menu_edit(event.key, pasted.as_deref()) {
                return Flow::Cancel;
            }
        }
        let menu_key = host.mod_key(ID, vc::KEY_MENU).map(|(key, _)| key).unwrap_or_default();
        vc::menu_key(event.key, event.modifiers & 1 != 0, &menu_key);
        click(host);
        Flow::Cancel
    }

    fn screen_char_typed_pre(&self, host: &dyn ClientHost, event: &mut ScreenCharTypedPreEvent<'_>) -> Flow {
        if !menu_shown(host) {
            return Flow::Continue;
        }
        vc::menu_char(event.c);
        Flow::Cancel
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extra_settings_survive_restart_and_reject_bad_player_keys() {
        let prefs = vc::Preferences {
            devices: ["USB Mic".into(), String::new()],
            width: 1,
            group_hud: false,
            volumes: [(u128::MAX, 40), (0, 75)].into_iter().collect(),
        };
        let bytes = serde_json::to_vec(&Saved::from(prefs)).unwrap();
        let mut saved: Saved = serde_json::from_slice(&bytes).unwrap();
        saved.volumes.insert("invalid".into(), 20);
        let back: vc::Preferences = saved.into();
        assert_eq!(back.width, 1);
        assert_eq!(back.devices[0], "USB Mic");
        assert!(!back.group_hud);
        assert_eq!(back.volumes.len(), 2);
        assert_eq!(back.volumes[&u128::MAX], 40);
        assert_eq!(back.volumes[&0], 75);
    }

    #[test]
    fn every_setting_and_key_is_taken_and_has_its_words() {
        let lang = include_str!("../../assets/voicechat/lang/en_us.json");
        let named = |key: &str| assert!(lang.contains(&format!("\"{key}\":")), "no words for {key}");
        for spec in settings() {
            spec.check().unwrap();
            named(&spec.label);
            named(spec.tooltip.as_deref().unwrap());
            if let mod_api::SettingKind::Choice { options, .. } = &spec.kind {
                options.iter().for_each(|option| named(option));
            }
        }
        for (name, ..) in vc::HOTKEYS {
            named(&format!("voicechat.key.{name}"));
        }
    }

    /// What the engine keeps, the settings page reads back as the same value.
    #[test]
    fn the_settings_page_reads_what_the_engine_keeps() {
        let ours = vc::Settings {
            mode: vc::net::Mode::Voice,
            muted: true,
            disabled: true,
            volume: 35,
            mic_gain: 500,
            threshold: -127,
            protocol: vc::Protocol::V27,
            hud: false,
            group_labels: false,
        };
        let stored = ours.stored();
        let specs = settings();
        assert_eq!(stored.len(), specs.len());
        for spec in specs {
            let (_, text) = stored.iter().find(|(key, _)| *key == spec.key).unwrap();
            assert_eq!(spec.store(spec.read(Some(text))).as_ref(), Some(text), "{}", spec.key);
        }
    }

    #[test]
    fn payloads_go_out_as_vanilla_frames_them() {
        let packet = custom_payload("voicechat:request_secret", &[0, 0, 0, 20]).unwrap();
        assert_eq!(packet.id.to_string(), "minecraft:custom_payload");
        assert_eq!(packet.body, [&[24][..], b"voicechat:request_secret", &[0, 0, 0, 20]].concat());
    }

    #[test]
    fn brings_over_the_servers_of_1x() {
        let instance = std::env::temp_dir().join(format!("voicechat-test-{}", std::process::id()));
        let kept = instance.join("horizon-mods/.horizon-mod-data/voicechat");
        std::fs::create_dir_all(&kept).unwrap();
        std::fs::write(kept.join("compat.play.example.net_25570"), "21").unwrap();
        std::fs::write(kept.join("volume"), "100").unwrap();
        let text = servers_of_1x(&instance);
        std::fs::remove_dir_all(&instance).unwrap();
        assert_eq!(text, "play.example.net_25570 21\n");
        assert_eq!(servers_of_1x(&instance), "");
    }
}
