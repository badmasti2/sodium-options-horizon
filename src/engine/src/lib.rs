//! Horizon Voice Chat: a client for the Simple Voice Chat protocol (an
//! unofficial one, not affiliated with Simple Voice Chat or its author), speaking it so a Horizon player talks with players on the
//! Java mod on any server that has the voice chat plugin or mod.
//!
//! The game thread calls [`tick`], [`payload`], [`key`], [`command`] and the
//! HUD and menu functions; the voice runs on threads of its own.
pub mod audio;
pub mod buf;
pub mod crypt;
pub mod dns;
pub mod labels;
pub mod mix;
pub mod net;
pub mod opus;
pub mod proto;
pub mod ui;

use audio::{AudioIo, Devices, MicQueue};
use mix::{Listener, Mixer};
use net::{Conn, Mode, Shared, Status};
use proto::{COMPAT_26, COMPAT_27, Group, PlayerState, Secret};
use std::collections::{BTreeMap, HashMap};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, LazyLock, Mutex, MutexGuard};
use std::time::{Duration, Instant};

pub const ID: &str = "voicechat";

pub const KEY_PTT: &str = "push_to_talk";
pub const KEY_WHISPER: &str = "whisper";
pub const KEY_MUTE: &str = "mute";
pub const KEY_DISABLE: &str = "disable";
pub const DEFAULT_PTT: &str = "key.keyboard.caps.lock";
pub const DEFAULT_WHISPER: &str = "key.keyboard.unknown";
pub const DEFAULT_MUTE: &str = "key.keyboard.j";
pub const DEFAULT_DISABLE: &str = "key.keyboard.k";
pub const KEY_MENU: &str = "menu";
pub const DEFAULT_MENU: &str = "key.keyboard.v";

/// The mod's keys: their name, what they do, and their default.
pub const KEY_HIDE: &str = "voice_hide_icons";
pub const KEY_GROUP: &str = "voice_group";
pub const KEY_SETTINGS: &str = "voice_settings";
pub const KEY_VOLUMES: &str = "voice_volumes";
pub const HOTKEYS: [(&str, &str, &str); 9] = [
    (KEY_MENU, "Open this menu", DEFAULT_MENU),
    // H is already Quick Waypoint in this bundle. Keep the existing binding.
    (KEY_HIDE, "Hide Icons", "key.keyboard.unknown"),
    (KEY_SETTINGS, "Voice Chat Settings", "key.keyboard.unknown"),
    (KEY_GROUP, "Group Management", "key.keyboard.unknown"),
    (KEY_VOLUMES, "Adjust Volumes", "key.keyboard.unknown"),
    (KEY_PTT, "Push to talk", DEFAULT_PTT),
    (KEY_WHISPER, "Whisper", DEFAULT_WHISPER),
    (KEY_MUTE, "Mute microphone", DEFAULT_MUTE),
    (KEY_DISABLE, "Voice chat off / on", DEFAULT_DISABLE),
];

/// A player's eyes above their feet (`Player.getEyeHeight`, standing).
pub const EYE_HEIGHT: f64 = 1.62;

/// The game's side of a tick in a server's world.
pub struct World<'a> {
    /// The address the player joined, as typed (`host` or `host:port`).
    pub address: &'a str,
    pub listener: Option<Listener>,
    /// Other players by UUID, at their eyes.
    pub players: Vec<(u128, [f64; 3])>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    PushToTalk,
    Whisper,
    Mute,
    Disable,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Protocol {
    Auto,
    V26,
    V27,
}

/// What the player chose, on the settings page, in the menu or with `/vc`.
#[derive(Clone, Debug, PartialEq)]
pub struct Settings {
    pub mode: Mode,
    pub muted: bool,
    pub disabled: bool,
    pub volume: u32,
    pub mic_gain: u32,
    pub threshold: i32,
    pub protocol: Protocol,
    pub hud: bool,
    pub group_labels: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            mode: Mode::PushToTalk,
            muted: false,
            disabled: false,
            volume: 100,
            mic_gain: 100,
            threshold: -50,
            protocol: Protocol::Auto,
            hud: true,
            group_labels: true,
        }
    }
}

impl Settings {
    /// Choices are kept as the option's index. Versions before 2.0 kept words
    /// (`voice`, `2.7`), which read as the same option.
    pub fn load(get: &dyn Fn(&str) -> Option<String>) -> Self {
        let d = Self::default();
        let num = |k: &str| get(k).and_then(|v| v.trim().parse::<f64>().ok()).filter(|v| v.is_finite()).map(|v| v.round() as i64);
        Self {
            mode: match get("mode").as_deref() {
                Some("1" | "voice") => Mode::Voice,
                _ => Mode::PushToTalk,
            },
            muted: get("muted").as_deref() == Some("true"),
            disabled: get("disabled").as_deref() == Some("true"),
            volume: num("volume").map_or(d.volume, |v| v.clamp(0, 300) as u32),
            mic_gain: num("mic_gain").map_or(d.mic_gain, |v| v.clamp(1, 1585) as u32),
            threshold: num("threshold").map_or(d.threshold, |v| v.clamp(-127, 0) as i32),
            protocol: match get("protocol").as_deref() {
                Some("1" | "2.6") => Protocol::V26,
                Some("2" | "2.7") => Protocol::V27,
                _ => Protocol::Auto,
            },
            hud: get("hud").as_deref() != Some("false"),
            group_labels: get("group_labels").as_deref() != Some("false"),
        }
    }

    pub fn stored(&self) -> Vec<(&'static str, String)> {
        vec![
            ("mode", if self.mode == Mode::Voice { "1" } else { "0" }.into()),
            ("muted", self.muted.to_string()),
            ("disabled", self.disabled.to_string()),
            ("volume", self.volume.to_string()),
            ("mic_gain", self.mic_gain.to_string()),
            ("threshold", self.threshold.to_string()),
            (
                "protocol",
                match self.protocol {
                    Protocol::Auto => "0",
                    Protocol::V26 => "1",
                    Protocol::V27 => "2",
                }
                .into(),
            ),
            ("hud", self.hud.to_string()),
            ("group_labels", self.group_labels.to_string()),
        ]
    }
}

/// One server visit.
struct Session {
    address: String,
    joined: Instant,
    /// The versions asked so far, and when the next is due.
    asked: Vec<i32>,
    next_ask: Instant,
    /// The version that answered here before.
    remembered: Option<i32>,
    secret: Option<Secret>,
    conn: Option<Conn>,
    audio: Option<AudioIo>,
    states: HashMap<u128, PlayerState>,
    groups: HashMap<u128, Group>,
    group: Option<u128>,
}

impl Session {
    fn new(address: &str, remembered: Option<i32>) -> Self {
        let now = Instant::now();
        Self {
            address: address.to_owned(),
            joined: now,
            asked: Vec::new(),
            // The server knows the player a moment after the join.
            next_ask: now + Duration::from_secs(1),
            remembered,
            secret: None,
            conn: None,
            audio: None,
            states: HashMap::new(),
            groups: HashMap::new(),
            group: None,
        }
    }

    /// The names of a group's members, sorted.
    fn members(&self, group: u128) -> Vec<String> {
        let mut names: Vec<String> =
            self.states.values().filter(|p| p.group == Some(group) && !p.disconnected).map(|p| p.name.clone()).collect();
        names.sort_by_key(|n| n.to_lowercase());
        names
    }

    fn own_name(&self) -> String {
        let own = self.secret.as_ref().map(|s| s.player);
        own.and_then(|id| self.states.get(&id)).map(|p| p.name.clone()).unwrap_or_default()
    }

    fn compat(&self) -> i32 {
        self.secret.as_ref().map_or(COMPAT_26, |s| s.compat)
    }

    /// The versions to ask, in order, three times for a server still starting.
    /// Only one version: a server may kick a client that asks with one it
    /// doesn't speak. Automatic uses the one that answered here before, else
    /// the releases'.
    fn plan(&self, protocol: Protocol) -> Vec<i32> {
        match protocol {
            Protocol::V26 => vec![COMPAT_26, COMPAT_26, COMPAT_26],
            Protocol::V27 => vec![COMPAT_27, COMPAT_27, COMPAT_27],
            Protocol::Auto => match self.remembered {
                Some(COMPAT_27) => vec![COMPAT_27, COMPAT_27, COMPAT_27],
                _ => vec![COMPAT_26, COMPAT_26, COMPAT_26],
            },
        }
    }
}

/// Extra presentation/device preferences live alongside the original host settings.
#[derive(Debug, Clone)]
pub struct Preferences {
    pub devices: [String; 2],
    pub width: u8,
    pub group_hud: bool,
    pub volumes: BTreeMap<u128, u32>,
}
impl Default for Preferences {
    fn default() -> Self {
        Self { devices: Default::default(), width: 0, group_hud: true, volumes: BTreeMap::new() }
    }
}
pub fn load_preferences(mut prefs: Preferences) {
    prefs.width = prefs.width.min(2);
    prefs.volumes.retain(|_, n| *n <= 400);
    audio::WIDTH.store(prefs.width, Ordering::Relaxed);
    let mut v = voice();
    v.shared.controls.lock().unwrap().player_volumes = prefs.volumes.iter().map(|(&id, &n)| (id, n as f32 / 100.)).collect();
    v.preferences = prefs;
}
pub fn pending_preferences() -> Option<Preferences> {
    let mut v = voice();
    if std::mem::take(&mut v.dirty) { Some(v.preferences.clone()) } else { None }
}
struct Voice {
    preferences: Preferences,
    dirty: bool,
    sliding: bool,
    preview: Option<audio::Preview>,
    test_error: Option<String>,
    settings: Settings,
    session: Option<Session>,
    /// Custom payloads for the server, sent at the tick.
    outbox: Vec<(String, Vec<u8>)>,
    /// Settings to write back, and chat lines for the player.
    store: Vec<(String, String)>,
    chat: Vec<String>,
    /// The protocol version each server answered, by [`server_name`], and
    /// whether that changed since it was last handed out to keep.
    servers: BTreeMap<String, i32>,
    servers_changed: bool,
    shared: Arc<Shared>,
    mixer: Arc<Mutex<Mixer>>,
    mic: Arc<MicQueue>,
    devices: Arc<Mutex<Devices>>,
    menu: ui::Menu,
}

fn voice() -> MutexGuard<'static, Voice> {
    static VOICE: LazyLock<Mutex<Voice>> = LazyLock::new(|| {
        Mutex::new(Voice {
            settings: Settings::default(),
            session: None,
            outbox: Vec::new(),
            store: Vec::new(),
            chat: Vec::new(),
            shared: Arc::default(),
            mixer: Arc::default(),
            mic: Arc::default(),
            devices: Arc::new(Mutex::new(Devices::default())),
            servers: BTreeMap::new(),
            servers_changed: false,
            menu: ui::Menu::default(),
            preferences: Preferences::default(),
            dirty: false,
            sliding: false,
            preview: None,
            test_error: None,
        })
    });
    VOICE.lock().unwrap_or_else(|e| e.into_inner())
}

static SOUND_CARD: AtomicBool = AtomicBool::new(true);

/// For tools and tests: leave the sound card alone, and feed [`mic_queue`]
/// and read [`mixer`] instead.
pub fn use_sound_card(on: bool) {
    SOUND_CARD.store(on, Ordering::Relaxed);
}

pub fn mic_queue() -> Arc<MicQueue> {
    voice().mic.clone()
}

pub fn room_route() -> Option<(String,bool)> {
    let v=voice();
    if v.settings.disabled || v.settings.volume==0 || v.session.as_ref()?.secret.is_none()
        || *v.shared.status.lock().unwrap()!=Status::Connected {return None}
    Some((v.preferences.devices[1].clone(), !v.settings.muted))
}

pub fn mixer() -> Arc<Mutex<Mixer>> {
    voice().mixer.clone()
}

/// The name a server's remembered version is kept under.
fn server_name(address: &str) -> String {
    let clean = |c: char| if c.is_ascii_alphanumeric() || c == '.' || c == '-' { c } else { '_' };
    address.to_lowercase().chars().map(clean).collect()
}

/// The versions servers answered, as [`servers_text`] writes them: a line each,
/// the server's name and the version. Anything else is skipped.
pub fn load_servers(text: &str) {
    let line = |line: &str| {
        let (name, compat) = line.split_once(' ')?;
        let compat = compat.trim().parse().ok().filter(|c| [COMPAT_26, COMPAT_27].contains(c))?;
        Some((name.to_owned(), compat))
    };
    voice().servers.extend(text.lines().filter_map(line));
}

fn servers_text(servers: &BTreeMap<String, i32>) -> String {
    servers.iter().map(|(name, compat)| format!("{name} {compat}\n")).collect()
}

impl Voice {
    fn apply_controls(&self) {
        let s = &self.settings;
        let mut c = self.shared.controls.lock().unwrap();
        c.mode = s.mode;
        c.muted = s.muted;
        c.disabled = s.disabled;
        c.volume = s.volume as f32 / 100.0;
        c.mic_gain = s.mic_gain as f32 / 100.0;
        c.threshold_db = s.threshold as f32;
        drop(c);
        if s.disabled {
            self.mixer.lock().unwrap().clear();
        }
    }

    fn save(&mut self) {
        self.apply_controls();
        let stored = self.settings.stored();
        self.store.extend(stored.into_iter().map(|(k, v)| (k.to_owned(), v)));
    }

    fn send(&mut self, (channel, data): (&str, Vec<u8>)) {
        self.outbox.push((channel.to_owned(), data));
    }

    /// Tells the server whether the player muted or turned voice chat off.
    fn send_state(&mut self) {
        let Some(compat) = self.session.as_ref().filter(|s| s.secret.is_some()).map(Session::compat) else {
            return;
        };
        let (muted, disabled) = (self.settings.muted, self.settings.disabled);
        self.send(proto::update_state(compat, muted, disabled));
    }

    fn leave(&mut self) {
        // The connection's threads stop as it drops.
        self.session = None;
        self.shared.controls.lock().unwrap().player_volumes.retain(|id, _| self.preferences.volumes.contains_key(id));
        self.outbox.clear();
        self.shared.transmitting.store(false, Ordering::Relaxed);
        self.shared.talking.lock().unwrap().clear();
        *self.shared.status.lock().unwrap() = Status::Idle;
        *self.shared.mic_error.lock().unwrap() = None;
        self.mixer.lock().unwrap().clear();
    }

    fn on_secret(&mut self, data: &[u8]) {
        let Ok(secret) = Secret::parse(data) else {
            self.chat.push("Voice chat: the server sent a secret this version can't read".into());
            return;
        };
        let Some(session) = self.session.as_mut() else { return };
        if session.remembered != Some(secret.compat) {
            session.remembered = Some(secret.compat);
            self.servers.insert(server_name(&session.address), secret.compat);
            self.servers_changed = true;
        }
        // A new secret replaces the connection.
        session.conn = None;
        let server = match proto::split_host_port(&session.address) {
            Some((host, port)) => (host, port.unwrap_or(25565)),
            None => (session.address.clone(), 25565),
        };
        if let Err(e) = opus::check() {
            *self.shared.mic_error.lock().unwrap() = Some(e.clone());
            self.chat.push(format!("Voice chat can't start: {e}"));
        }
        session.secret = Some(secret.clone());
        session.conn = Some(Conn::start(secret, server, self.shared.clone(), self.mixer.clone(), self.mic.clone()));
        self.send_state();
    }

    fn on_payload(&mut self, channel: &str, data: &[u8]) {
        if channel == "voicechat:secret" {
            self.on_secret(data);
            return;
        }
        let Some(session) = self.session.as_mut() else { return };
        let compat = session.compat();
        match channel {
            "voicechat:states" => {
                if let Ok(states) = PlayerState::parse_all(data, compat) {
                    session.states = states.into_iter().map(|s| (s.uuid, s)).collect();
                    // "Other" applies to unlisted sounds, never to a named player just because the slider has not been touched.
                    let mut controls = self.shared.controls.lock().unwrap();
                    controls.player_volumes.retain(|id, _| self.preferences.volumes.contains_key(id));
                    for id in session.states.keys() {
                        controls.player_volumes.entry(*id).or_insert(1.);
                    }
                }
            }
            "voicechat:state" => {
                if let Ok(s) = PlayerState::parse(data, compat) {
                    self.shared.controls.lock().unwrap().player_volumes.entry(s.uuid).or_insert(1.);
                    session.states.insert(s.uuid, s);
                }
            }
            "voicechat:remove_state" => {
                if let Ok(id) = proto::parse_uuid(data) {
                    session.states.remove(&id);
                    if !self.preferences.volumes.contains_key(&id) {
                        self.shared.controls.lock().unwrap().player_volumes.remove(&id);
                    }
                }
            }
            "voicechat:add_group" => {
                if let Ok(g) = Group::parse(data) {
                    session.groups.insert(g.id, g);
                }
            }
            "voicechat:remove_group" => {
                if let Ok(id) = proto::parse_uuid(data) {
                    session.groups.remove(&id);
                }
            }
            "voicechat:joined_group" => {
                if let Ok((group, wrong_password)) = proto::parse_joined_group(data) {
                    if wrong_password {
                        self.chat.push("Voice chat: wrong group password".into());
                        self.menu.say("Wrong password", true);
                    } else {
                        session.group = group;
                        let name = group.and_then(|g| session.groups.get(&g)).map(|g| g.name.clone());
                        match &name {
                            Some(n) => self.menu.say(format!("Joined {n}"), false),
                            None if group.is_some() => self.menu.say("Joined the group", false),
                            None => self.menu.say("Left the group", false),
                        }
                        self.chat.push(match name {
                            Some(n) => format!("Voice chat: joined the group {n}"),
                            None if group.is_some() => "Voice chat: joined a group".into(),
                            None => "Voice chat: left the group".into(),
                        });
                    }
                }
            }
            _ => {}
        }
    }

    fn tick(&mut self, world: World) {
        self.shared.beat();
        if self.session.as_ref().is_some_and(|s| s.address != world.address) {
            self.leave();
        }
        if self.session.is_none() {
            let remembered = self.servers.get(&server_name(world.address)).copied();
            self.session = Some(Session::new(world.address, remembered));
            self.send(("minecraft:register", proto::register_payload()));
        }
        if let Some(l) = world.listener {
            *self.shared.listener.lock().unwrap() = l;
        }
        *self.shared.players.lock().unwrap() = world.players.into_iter().collect();

        let protocol = self.settings.protocol;
        let session = self.session.as_mut().expect("made above");
        let now = Instant::now();
        if session.secret.is_none() && now >= session.next_ask {
            let plan = session.plan(protocol);
            if let Some(&compat) = plan.get(session.asked.len()) {
                session.asked.push(compat);
                session.next_ask = now + Duration::from_secs(3);
                self.send(proto::request_secret(compat));
            }
        }
        // The connection timed out: ask again, as the mod reconnects.
        let session = self.session.as_mut().expect("made above");
        let failed = matches!(*self.shared.status.lock().unwrap(), Status::Failed(_));
        if failed && session.secret.is_some() && now - session.joined > Duration::from_secs(5) {
            let compat = session.compat();
            session.secret = None;
            session.conn = None;
            session.asked.clear();
            session.next_ask = now + Duration::from_secs(5);
            session.remembered = Some(compat);
        }
        // The sound card opens with the connection, and again if it closed itself.
        if self.preview.is_none()
            && session.conn.is_some()
            && session.audio.as_ref().is_none_or(AudioIo::closed)
            && SOUND_CARD.load(Ordering::Relaxed)
        {
            session.audio = Some(AudioIo::start(
                self.shared.clone(),
                self.mixer.clone(),
                self.mic.clone(),
                self.devices.clone(),
                self.preferences.devices.clone(),
            ));
        }
    }
}

/// A tick in a server's world (`world`), or out of one (None). Returns the
/// custom payloads to send the server and what to keep.
pub fn tick(world: Option<World>) -> Tick {
    let mut v = voice();
    if !v.menu.open || v.preview.as_ref().is_some_and(audio::Preview::done) {
        if let Some(test) = v.preview.take() {
            v.test_error = test.error()
        }
    }
    match world {
        Some(w) => v.tick(w),
        None => {
            if v.session.is_some() {
                v.leave();
            }
        }
    }
    Tick {
        payloads: std::mem::take(&mut v.outbox),
        store: std::mem::take(&mut v.store),
        servers: std::mem::take(&mut v.servers_changed).then(|| servers_text(&v.servers)),
        chat: std::mem::take(&mut v.chat),
    }
}

#[derive(Default)]
pub struct Tick {
    pub payloads: Vec<(String, Vec<u8>)>,
    /// Settings to keep.
    pub store: Vec<(String, String)>,
    /// The servers' versions to keep, when they changed: [`load_servers`] reads them.
    pub servers: Option<String>,
    pub chat: Vec<String>,
}

/// Payloads the connection couldn't take yet: first in line at the next tick.
pub fn unsent(payloads: Vec<(String, Vec<u8>)>) {
    voice().outbox.splice(0..0, payloads);
}

/// Whether voice chat runs here, so where the other players are matters.
pub fn in_use() -> bool {
    voice().session.as_ref().is_some_and(|s| s.secret.is_some())
}

/// A custom payload from the server: true when it was the voice chat's.
pub fn payload(channel: &str, data: &[u8]) -> bool {
    if !channel.starts_with("voicechat:") {
        return false;
    }
    voice().on_payload(channel, data);
    true
}

/// A key went down or up. Returns a line for the chat, for toggles.
pub fn key(which: Key, down: bool) -> Option<String> {
    let mut v = voice();
    match which {
        Key::PushToTalk => v.shared.controls.lock().unwrap().ptt = down,
        Key::Whisper => v.shared.controls.lock().unwrap().whisper = down,
        Key::Mute if down => {
            v.settings.muted = !v.settings.muted;
            v.save();
            v.send_state();
            return Some(if v.settings.muted { "Microphone muted" } else { "Microphone on" }.into());
        }
        Key::Disable if down => {
            v.settings.disabled = !v.settings.disabled;
            v.save();
            v.send_state();
            return Some(if v.settings.disabled { "Voice chat off" } else { "Voice chat on" }.into());
        }
        _ => {}
    }
    None
}

impl Voice {
    /// Where the voice is going and what has come back, to tell a blocked
    /// port from packets this client can't read.
    fn view(&self, hotkeys: Vec<(String, String)>) -> ui::View {
        let session = self.session.as_ref();
        let connected = session.is_some_and(|s| s.secret.is_some()) && *self.shared.status.lock().unwrap() == Status::Connected;
        let mut groups = vec![];
        let mut players = vec![];
        let mut other = 100;
        if matches!(
            self.menu.page,
            ui::Page::Groups | ui::Page::Members | ui::Page::Volumes | ui::Page::Create | ui::Page::Password | ui::Page::Home
        ) {
            let amounts = self.shared.controls.lock().unwrap().player_volumes.clone();
            let percent = |id| amounts.get(&id).map(|v| (*v * 100.).round() as i32).unwrap_or(100);
            other = percent(0);
            if let Some(s) = session {
                for g in s.groups.values().filter(|g| !g.hidden || s.group == Some(g.id)) {
                    if self.menu.page == ui::Page::Home && s.group != Some(g.id) {
                        continue;
                    }
                    groups.push(ui::GroupRow {
                        id: g.id,
                        name: g.name.clone(),
                        has_password: g.has_password,
                        members: Vec::new(),
                        ours: s.group == Some(g.id),
                        kind: g.kind,
                    });
                }
                if self.menu.page != ui::Page::Home {
                    let talking = self.shared.talking.lock().unwrap();
                    for player in s.states.values().filter(|m| !m.disconnected) {
                        players.push(ui::Player {
                            id: player.uuid,
                            name: player.name.clone(),
                            group: player.group,
                            disabled: player.disabled,
                            talking: talking.get(&player.uuid).is_some_and(|(t, _)| t.elapsed() < Duration::from_millis(300)),
                            percent: percent(player.uuid),
                            own: s.secret.as_ref().is_some_and(|secret| secret.player == player.uuid),
                        });
                    }
                    players.sort_by_cached_key(|m| m.name.to_lowercase());
                    if self.menu.page == ui::Page::Groups {
                        let indices: HashMap<_, _> = groups.iter().enumerate().map(|(i, g)| (g.id, i)).collect();
                        for m in &players {
                            if let Some(i) = m.group.and_then(|id| indices.get(&id)) {
                                groups[*i].members.push(m.name.clone())
                            }
                        }
                    }
                    groups.sort_by_cached_key(|g| g.name.to_lowercase());
                }
            }
        }
        ui::View {
            settings: self.settings.clone(),
            connected,
            groups_enabled: session.and_then(|s| s.secret.as_ref()).is_some_and(|s| s.groups),
            groups,
            players,
            other,
            ptt: hotkeys.into_iter().find(|(key, _)| key == "Push to talk").map(|(_, key)| key).unwrap_or_default(),
            group_hud: self.preferences.group_hud,
            audio: self.preferences.width,
            devices: self.menu.devices.clone(),
            selected: self.preferences.devices[usize::from(self.menu.page == ui::Page::Speaker)].clone(),
            testing: self.preview.is_some(),
            level_db: self.preview.as_ref().map_or(-127., |t| f32::from_bits(t.level.load(Ordering::Relaxed))),
            test_error: self.test_error.clone(),
        }
    }
    fn switch_page(&mut self, page: ui::Page) {
        self.preview = None;
        self.test_error = None;
        self.menu.go(page);
        if matches!(page, ui::Page::Mic | ui::Page::Speaker) {
            self.menu.devices = audio::names(page == ui::Page::Mic)
        }
    }
    fn adjust(&mut self, k: ui::Slider, n: i32) {
        use ui::Slider::*;
        match k {
            Volume => self.settings.volume = n.clamp(0, 300) as u32,
            Gain => self.settings.mic_gain = n.clamp(1, 1585) as u32,
            Threshold => self.settings.threshold = n.clamp(-127, 0),
            Player(id) => {
                let n = n.clamp(0, 400) as u32;
                self.shared.controls.lock().unwrap().player_volumes.insert(id, n as f32 / 100.);
                self.preferences.volumes.insert(id, n);
                self.dirty = true;
                return;
            }
            Scroll => return,
        }
        self.apply_controls();
        if let Some(test) = &self.preview {
            test.gain.store((self.settings.mic_gain as f32 / 100.).to_bits(), Ordering::Relaxed)
        }
        self.sliding = true;
    }
    fn finish_slider(&mut self) {
        if std::mem::take(&mut self.sliding) {
            self.save()
        }
    }
    fn preview(&mut self, mic: bool) {
        self.test_error = None;
        if self.preview.take().is_some() {
            return;
        }
        if !SOUND_CARD.load(Ordering::Relaxed) {
            self.test_error = Some("Playback unavailable".into());
            return;
        }
        // Close only device handles. The same connection stays live, and the
        // local preview owns a private queue instead of feeding the encoder.
        if let Some(session) = &mut self.session {
            session.audio = None
        }
        self.mic.samples.lock().unwrap().clear();
        let [input, output] = self.preferences.devices.clone();
        self.preview = Some(audio::Preview::start(mic.then_some(input), output, self.settings.mic_gain as f32 / 100.));
    }
    /// What a click or Enter in the menu asks of the voice chat.
    fn menu_action(&mut self, action: ui::Action) {
        use ui::Action as A;
        let Some(action) = self.menu.act(action) else {
            if !self.menu.open {
                self.preview = None;
                self.finish_slider()
            }
            return;
        };
        let group_name =
            |v: &Voice, id: u128| v.session.as_ref().and_then(|s| s.groups.get(&id)).map(|g| (g.name.clone(), g.has_password));
        match action {
            A::Mode => {
                self.settings.mode = if self.settings.mode == Mode::Voice { Mode::PushToTalk } else { Mode::Voice };
                self.save();
            }
            A::Mute => {
                self.settings.muted = !self.settings.muted;
                self.save();
                self.send_state();
            }
            A::Disable => {
                self.settings.disabled = !self.settings.disabled;
                self.save();
                self.send_state();
            }
            A::Page(page) => self.switch_page(page),
            A::Hide => {
                self.settings.hud = !self.settings.hud;
                self.save()
            }
            A::GroupHud => {
                self.preferences.group_hud = !self.preferences.group_hud;
                self.dirty = true
            }
            A::Set(k, n) => self.adjust(k, n),
            A::Audio => {
                self.preferences.width = (self.preferences.width + 1) % 3;
                audio::WIDTH.store(self.preferences.width, Ordering::Relaxed);
                self.dirty = true;
            }
            A::Device(i) => {
                let Some(name) = self.menu.devices.get(i).cloned() else { return };
                let idx = usize::from(self.menu.page == ui::Page::Speaker);
                if self.preferences.devices[idx] != name {
                    self.preview = None;
                    self.test_error = None;
                    self.preferences.devices[idx] = name;
                    self.dirty = true;
                    if let Some(s) = &mut self.session {
                        s.audio = None
                    }
                }
            }
            A::Test => self.preview(true),
            A::SpeakerTest => self.preview(false),
            A::Join(id) => match group_name(self, id) {
                Some((_, true)) => {
                    self.switch_page(ui::Page::Password);
                    self.menu.joining = Some(id);
                    self.menu.join_password.clear();
                    self.menu.focus = Some(ui::Field::JoinPassword);
                }
                Some((name, false)) => {
                    self.send(proto::join_group(id, None));
                    self.menu.say(format!("Joining {name}..."), false);
                }
                None => {}
            },
            A::JoinWithPassword => {
                let Some(id) = self.menu.joining else { return };
                let password = std::mem::take(&mut self.menu.join_password);
                self.menu.focus = None;
                if password.is_empty() {
                    self.menu.say("Type the group's password first", true);
                    self.menu.joining = Some(id);
                    self.menu.focus = Some(ui::Field::JoinPassword);
                    return;
                }
                let name = group_name(self, id).map(|(n, _)| n).unwrap_or_default();
                self.send(proto::join_group(id, Some(&password)));
                self.menu.say(format!("Joining {name}..."), false);
            }
            A::Leave => {
                self.send(proto::leave_group());
                self.menu.say("Leaving the group...", false);
            }
            A::Create => {
                let name = self.menu.name.trim().to_owned();
                if name.is_empty() {
                    self.menu.say("Type a name for the group", true);
                    self.menu.focus = Some(ui::Field::Name);
                    return;
                }
                if self.session.as_ref().is_none_or(|s| s.secret.is_none()) {
                    self.menu.say("Voice chat isn't connected", true);
                    return;
                }
                let password = std::mem::take(&mut self.menu.password);
                let password = (!password.is_empty()).then_some(password);
                self.send(proto::create_group(&name, password.as_deref(), self.menu.kind));

                self.menu.say(format!("Creating {name}..."), false);
            }
            _ => {}
        }
    }
}

/// Opens the menu, opened by a key typing `opened_by`.
pub fn menu_open(opened_by: Option<char>) {
    voice().menu.open(opened_by);
}

pub fn menu_is_open() -> bool {
    voice().menu.open
}

/// The game's screen is (`ours`) or isn't the menu.
pub fn menu_sync(ours: bool) {
    let mut v = voice();
    v.menu.sync_open(ours);
    if !ours {
        v.preview = None;
        v.finish_slider();
    }
}

/// Whether the game should close the menu now (once).
pub fn menu_take_close() -> bool {
    voice().menu.take_close()
}

/// Draws the menu; `hotkeys` are what each key does and its key's name.
pub fn menu_draw(size: [f32; 2], mouse: [f32; 2], measure: &dyn Fn(&str) -> f32, hotkeys: Vec<(String, String)>) -> Vec<ui::Draw> {
    let mut v = voice();
    let view = v.view(hotkeys);
    v.menu.draw(&view, size, mouse, measure)
}

pub fn menu_shortcut(name: &str, key: Option<char>) -> bool {
    let mut v = voice();
    let page = match name {
        KEY_HIDE => {
            v.menu_action(ui::Action::Hide);
            return false;
        }
        KEY_GROUP => {
            if !v.session.as_ref().and_then(|s| s.secret.as_ref()).is_some_and(|s| s.groups)
                || *v.shared.status.lock().unwrap() != Status::Connected
            {
                v.chat.push("Voice chat not connected or groups are disabled on this server".into());
                return false;
            }
            if v.session.as_ref().is_some_and(|s| s.group.is_some()) { ui::Page::Members } else { ui::Page::Groups }
        }
        KEY_SETTINGS => ui::Page::Settings,
        KEY_VOLUMES => ui::Page::Volumes,
        _ => ui::Page::Home,
    };
    v.menu.open(key);
    if page != ui::Page::Home {
        v.switch_page(page)
    }
    true
}
pub fn menu_settings() {
    let mut v = voice();
    v.menu.open(None);
    v.switch_page(ui::Page::Settings)
}
pub fn menu_outside(outside: bool) {
    voice().menu.outside = outside
}
pub fn menu_drag(at: [f32; 2]) {
    let mut v = voice();
    if let Some(a) = v.menu.drag_to(at) {
        v.menu_action(a)
    }
}
pub fn menu_release() {
    let mut v = voice();
    v.menu.release();
    v.finish_slider()
}
pub fn menu_binding() -> Option<String> {
    voice().menu.rebind.take()
}
pub fn menu_clicked() -> bool {
    std::mem::take(&mut voice().menu.click)
}
pub fn menu_notice(s: &str) {
    voice().menu.say(s, true)
}
pub fn menu_pointer(at: [f32; 2], button: i32) {
    let mut v = voice();
    if v.menu.listening {
        v.menu.listening = false;
        if button != 0 {
            v.menu.rebind = Some(match button {
                1 => "key.mouse.right".into(),
                2 => "key.mouse.middle".into(),
                n => format!("key.mouse.{}", n + 1),
            });
            return;
        }
        if v.menu
            .hit_rect(&ui::Action::Rebind)
            .is_some_and(|[x, y, w, h]| at[0] >= x && at[0] < x + w && at[1] >= y && at[1] < y + h)
        {
            return;
        }
    }
    if button != 0 {
        if button == 1
            && v.menu
                .hit_rect(&ui::Action::Kind)
                .is_some_and(|[x, y, w, h]| at[0] >= x && at[0] < x + w && at[1] >= y && at[1] < y + h)
        {
            v.menu.kind = (v.menu.kind + 2) % 3;
            v.menu.click = true;
        }
        return;
    }
    v.finish_slider();
    if let Some(action) = v.menu.hit(at) {
        v.menu_action(action)
    }
}
pub fn menu_edit(key: &str, text: Option<&str>) -> bool {
    let mut v = voice();
    if v.menu.focus.is_none() {
        return false;
    }
    match key {
        "key.keyboard.a" => v.menu.select_all(),
        "key.keyboard.v" => {
            for c in text.unwrap_or_default().chars().take(32) {
                v.menu.char_typed(c)
            }
        }
        _ => return false,
    }
    true
}
pub fn menu_click(at: [f32; 2]) {
    menu_pointer(at, 0)
}
/// A key on the menu: `menu_key` (the open key) closes it unless a field
/// takes the typing.
pub fn menu_key(key: &str, shift: bool, menu_key: &str) {
    let mut v = voice();
    if key == menu_key && v.menu.page == ui::Page::Home && !v.menu.typing() {
        v.menu.close();
        return;
    }
    if matches!(key, "key.keyboard.left" | "key.keyboard.right")
        && let Some(k) = v.menu.focused_slider()
    {
        let n = match k {
            ui::Slider::Volume => v.settings.volume as i32,
            ui::Slider::Gain => v.settings.mic_gain as i32,
            ui::Slider::Threshold => v.settings.threshold,
            ui::Slider::Player(id) => v.preferences.volumes.get(&id).copied().unwrap_or(100) as i32,
            ui::Slider::Scroll => return,
        };
        let direction = if key == "key.keyboard.right" { 1 } else { -1 };
        let next =
            if k == ui::Slider::Gain { ((n as f32) * (10f32.powf(direction as f32 / 20.))).round() as i32 } else { n + direction };
        v.adjust(k, if next == n { n + direction } else { next });
        v.finish_slider();
        return;
    }
    if let Some(action) = v.menu.key(key, shift) {
        v.menu.click = !matches!(action, ui::Action::Focus(_) | ui::Action::Close);
        v.menu_action(action);
    }
}

pub fn menu_char(c: char) {
    voice().menu.char_typed(c);
}

pub fn menu_scroll(steps: f64) {
    voice().menu.scroll_by(steps.signum() as i32);
}

/// `key.keyboard.v` → `v`: the character a key types, for single letters
/// and digits.
pub fn key_char(key: &str) -> Option<char> {
    let name = key.strip_prefix("key.keyboard.")?;
    let mut chars = name.chars();
    let c = chars.next()?;
    chars.next().is_none().then_some(c)
}

/// Reads the kept settings (`get`): at the start, and after the player changed
/// one on the settings page. Ones kept as a version before 2.0 did are handed
/// out to keep again, as the settings page reads them.
pub fn load(get: &dyn Fn(&str) -> Option<String>) {
    let mut v = voice();
    let new = Settings::load(get);
    let old = std::mem::replace(&mut v.settings, new);
    v.apply_controls();
    let words = |(k, value): &(&str, String)| ["mode", "protocol"].contains(k) && get(k).is_some_and(|kept| kept != *value);
    let again: Vec<_> = v.settings.stored().into_iter().filter(words).map(|(k, value)| (k.to_owned(), value)).collect();
    v.store.extend(again);
    if (old.muted, old.disabled) != (v.settings.muted, v.settings.disabled) {
        v.send_state();
    }
}

#[derive(Default)]
pub struct Hud {
    pub icon: Option<&'static str>,
    pub members: Vec<(u128, bool, bool)>,
    pub speakers: Vec<([f64; 3], &'static str)>,
}
pub fn overlay(show_own: bool, show_others: bool) -> Hud {
    let v = voice();
    let mut hud = Hud::default();
    let Some(s) = v.session.as_ref().filter(|_| v.settings.hud) else { return hud };
    let online = s.secret.is_some() && *v.shared.status.lock().unwrap() == Status::Connected;
    let talking = v.shared.transmitting.load(Ordering::Relaxed);
    hud.icon = if !online {
        (s.joined.elapsed() >= Duration::from_secs(5)).then_some("disconnected")
    } else if v.settings.disabled {
        Some("speaker_off")
    } else if v.settings.muted {
        Some("microphone_off")
    } else if talking {
        Some(if v.shared.controls.lock().unwrap().whisper { "microphone_whisper" } else { "microphone" })
    } else {
        None
    };
    if !online {
        return hud;
    }
    let members = v.preferences.group_hud && s.group.is_some();
    if !members && !show_others {
        return hud;
    }
    let own = s.secret.as_ref().map(|ss| ss.player);
    let active = v.shared.talking.lock().unwrap();
    let players = v.shared.players.lock().unwrap();
    if members {
        for m in s.states.values().filter(|m| m.group == s.group && !m.disconnected) {
            let me = Some(m.uuid) == own;
            if me && !show_own {
                continue;
            }
            let speaking =
                if me { talking } else { active.get(&m.uuid).is_some_and(|(at, _)| at.elapsed() < Duration::from_millis(300)) };
            hud.members.push((m.uuid, speaking, m.disabled));
        }
        hud.members.sort_by(|a, b| s.states[&a.0].name.cmp(&s.states[&b.0].name));
    }
    if show_others {
        for (id, (at, whisper)) in active.iter() {
            if at.elapsed() >= Duration::from_millis(300) || Some(*id) == own {
                continue;
            }
            if let Some(&pos) = players.get(id) {
                hud.speakers.push((pos, if *whisper { "speaker_whisper" } else { "speaker" }))
            }
        }
    }
    hud
}

/// A line of the status the HUD shows, and its colour.
pub struct Line {
    pub text: String,
    pub rgb: u32,
}

const RED: u32 = 0xff5555;
pub fn faults() -> Vec<Line> {
    let v = voice();
    if !v.settings.hud || !v.session.as_ref().is_some_and(|s| s.secret.is_some()) {
        return Vec::new();
    }
    let mut lines = Vec::new();
    let line = |text: String, rgb| Line { text, rgb };
    if let Status::Failed(e) = &*v.shared.status.lock().unwrap() {
        lines.push(Line { text: format!("Voice chat: {e}"), rgb: RED })
    }
    if let Some(e) = v.shared.mic_error.lock().unwrap().as_ref() {
        lines.push(line(format!("Voice chat: {e}"), RED));
    }
    if let Err(e) = &v.devices.lock().unwrap().input
        && e != "not open"
    {
        lines.push(line(format!("Microphone: {e}"), RED));
    }
    if let Err(e) = &v.devices.lock().unwrap().output
        && e != "not open"
    {
        lines.push(line(format!("Speakers: {e}"), RED));
    }
    lines
}

pub fn group_labels(camera: &labels::Camera<'_>, size: [f32; 2]) -> Vec<labels::Label> {
    let v = voice();
    let Some(session) = v.session.as_ref().filter(|s| v.settings.hud && v.settings.group_labels && s.secret.is_some()) else {
        return Vec::new();
    };
    let players = v.shared.players.lock().unwrap();
    let shown: Vec<([f64; 3], String, bool)> = players
        .iter()
        .filter_map(|(id, eye)| {
            let group = session.states.get(id)?.group?;
            // Hidden groups stay hidden, unless they are the player's own.
            let g = session.groups.get(&group).filter(|g| !g.hidden || session.group == Some(group))?;
            Some((*eye, g.name.clone(), session.group == Some(group)))
        })
        .collect();
    labels::place(camera, size, &shown)
}

/// A binding as the menu and the status name it: the modifiers held with it
/// (GLFW's bits) and the key.
pub fn binding_label(key: &str, modifiers: u32) -> String {
    let held = [(2, "Ctrl + "), (1, "Shift + "), (4, "Alt + ")];
    held.iter().filter(|(bit, _)| modifiers & bit != 0).map(|(_, name)| *name).chain([key_label(key).as_str()]).collect()
}

/// `key.keyboard.caps.lock` → `Caps Lock`.
fn key_label(key: &str) -> String {
    let name = key.strip_prefix("key.keyboard.").or_else(|| key.strip_prefix("key.mouse.")).unwrap_or(key);
    if name == "unknown" {
        return "not bound".into();
    }
    name.split('.')
        .map(|w| {
            let mut c = w.chars();
            c.next().map_or_else(String::new, |f| f.to_uppercase().chain(c).collect())
        })
        .collect::<Vec<_>>()
        .join(" ")
}

pub const COMMAND: &str = "vc";

const HELP: &[&str] = &[
    "/vc status - the connection, devices and who has voice chat",
    "/vc mute, /vc unmute - the microphone",
    "/vc off, /vc on - all of voice chat",
    "/vc mode ptt|voice - push to talk or voice activation",
    "/vc volume <0-300> - everyone's voices",
    "/vc volume <player> <0-400> - one player's voice",
    "/vc gain <1-1585> - the microphone's gain",
    "/vc threshold <-127-0> - the voice activation level, in dB",
    "/vc groups - the server's groups",
    "/vc join <group> [password], /vc leave",
    "/vc create <name> [password] [normal|open|isolated]",
];

/// `/vc …`, without the slash: the chat lines it answers, or None when the
/// command isn't the voice chat's.
pub fn command(line: &str) -> Option<Vec<String>> {
    let mut words = line.split_whitespace();
    if words.next() != Some(COMMAND) {
        return None;
    }
    let args: Vec<&str> = words.collect();
    let mut v = voice();
    let out = |s: &str| vec![s.to_owned()];
    Some(match args.as_slice() {
        [] | ["help"] => HELP.iter().map(|s| s.to_string()).collect(),
        ["status"] => v.status(),
        ["mute"] | ["unmute"] => {
            v.settings.muted = args[0] == "mute";
            v.save();
            v.send_state();
            out(if v.settings.muted { "Microphone muted" } else { "Microphone on" })
        }
        ["off"] | ["on"] => {
            v.settings.disabled = args[0] == "off";
            v.save();
            v.send_state();
            out(if v.settings.disabled { "Voice chat off" } else { "Voice chat on" })
        }
        ["mode", m] => {
            v.settings.mode = match *m {
                "voice" | "va" => Mode::Voice,
                "ptt" | "push" => Mode::PushToTalk,
                _ => return Some(out("Modes: ptt, voice")),
            };
            v.save();
            out(if v.settings.mode == Mode::Voice { "Voice activation" } else { "Push to talk" })
        }
        ["volume", n] => match n.parse::<u32>() {
            Ok(n) if n <= 300 => {
                v.settings.volume = n;
                v.save();
                vec![format!("Voice volume {n}%")]
            }
            _ => out("Volume: 0 to 300"),
        },
        ["volume", name, n] => {
            let Ok(n) = n.parse::<u32>().map(|n| n.min(400)) else {
                return Some(out("Volume: 0 to 400"));
            };
            let id = v.session.as_ref().and_then(|s| s.states.values().find(|p| p.name.eq_ignore_ascii_case(name)).map(|p| p.uuid));
            match id {
                Some(id) => {
                    v.adjust(ui::Slider::Player(id), n as i32);
                    vec![format!("{name}'s voice at {n}%")]
                }
                None => vec![format!("No voice chat player named {name}")],
            }
        }
        ["gain", n] => match n.parse::<u32>() {
            Ok(n) if (1..=1585).contains(&n) => {
                v.settings.mic_gain = n;
                v.save();
                vec![format!("Microphone gain {n}%")]
            }
            _ => out("Gain: 1 to 1585"),
        },
        ["threshold", n] => match n.parse::<i32>() {
            Ok(n) if (-127..=0).contains(&n) => {
                v.settings.threshold = n;
                v.save();
                vec![format!("Voice activation at {n} dB (now {:.0} dB)", v.shared.level())]
            }
            _ => out("Threshold: -127 to 0 dB"),
        },
        ["groups"] => {
            let Some(s) = v.session.as_ref().filter(|s| s.secret.is_some()) else {
                return Some(out("Voice chat isn't connected"));
            };
            let mut groups: Vec<&Group> = s.groups.values().filter(|g| !g.hidden || s.group == Some(g.id)).collect();
            groups.sort_by_key(|g| g.name.to_lowercase());
            let lines: Vec<String> = groups
                .into_iter()
                .map(|g| {
                    let members = s.members(g.id);
                    format!(
                        "{}{}{}: {}",
                        g.name,
                        if g.has_password { " (password)" } else { "" },
                        if s.group == Some(g.id) { " (yours)" } else { "" },
                        if members.is_empty() { "nobody".to_owned() } else { members.join(", ") }
                    )
                })
                .collect();
            if lines.is_empty() { out("No groups yet: /vc create <name>") } else { lines }
        }
        ["join", name, rest @ ..] => {
            let found = v
                .session
                .as_ref()
                .and_then(|s| s.groups.values().find(|g| g.name.eq_ignore_ascii_case(name)).map(|g| (g.id, g.has_password)));
            match found {
                Some((id, has_password)) => {
                    let password = rest.first().copied();
                    if has_password && password.is_none() {
                        return Some(vec![format!("{name} needs a password: /vc join {name} <password>")]);
                    }
                    v.send(proto::join_group(id, password));
                    vec![format!("Joining {name}...")]
                }
                None => vec![format!("No group named {name}: /vc groups")],
            }
        }
        ["leave"] => {
            v.send(proto::leave_group());
            out("Leaving the group...")
        }
        ["create", name, rest @ ..] => {
            let (mut password, mut kind) = (None, 0i16);
            for word in rest {
                match *word {
                    "normal" => kind = 0,
                    "open" => kind = 1,
                    "isolated" => kind = 2,
                    p => password = Some(p),
                }
            }
            if v.session.as_ref().is_none_or(|s| s.secret.is_none()) {
                return Some(out("Voice chat isn't connected"));
            }
            v.send(proto::create_group(name, password, kind));
            vec![format!("Creating the group {name}...")]
        }
        _ => HELP.iter().map(|s| s.to_string()).collect(),
    })
}

impl Voice {
    fn status(&self) -> Vec<String> {
        let mut out = Vec::new();
        let Some(s) = self.session.as_ref() else {
            return vec!["Not on a server".into()];
        };
        match &s.secret {
            None if s.asked.len() >= s.plan(self.settings.protocol).len() => {
                out.push("This server has no Simple Voice Chat (or a version this client doesn't speak)".into())
            }
            None => out.push("Asking the server for voice chat...".into()),
            Some(secret) => {
                let version = if secret.compat >= COMPAT_27 { "2.7" } else { "2.6.x" };
                out.push(format!(
                    "Voice chat {:?} (protocol {version}, distance {:.0} blocks)",
                    *self.shared.status.lock().unwrap(),
                    secret.distance
                ));
            }
        }
        let d = self.devices.lock().unwrap();
        let dev = |r: &Result<String, String>| r.clone().unwrap_or_else(|e| format!("none ({e})"));
        out.push(format!("Microphone: {}, speakers: {}", dev(&d.input), dev(&d.output)));
        if let Some(e) = self.shared.mic_error.lock().unwrap().as_ref() {
            out.push(format!("Problem: {e}"));
        }
        let mut names: Vec<String> = s
            .states
            .values()
            .filter(|p| !p.disconnected)
            .map(|p| {
                format!(
                    "{}{}",
                    p.name,
                    if p.disabled {
                        " (off)"
                    } else if p.muted {
                        " (muted)"
                    } else {
                        ""
                    }
                )
            })
            .collect();
        names.sort();
        if !names.is_empty() {
            out.push(format!("With voice chat: {}", names.join(", ")));
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn world(address: &str) -> World<'_> {
        World { address, listener: None, players: Vec::new() }
    }

    /// The tests share the one voice chat.
    static SERIAL: Mutex<()> = Mutex::new(());

    #[test]
    fn asks_for_the_secret_with_one_version() {
        let _serial = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
        let t = tick(Some(world("play.example.net")));
        assert_eq!(t.payloads[0].0, "minecraft:register");
        assert!(t.payloads.iter().all(|(c, _)| c != "voicechat:request_secret"));
        voice().session.as_mut().unwrap().next_ask = Instant::now();
        let t = tick(Some(world("play.example.net")));
        assert_eq!(t.payloads, vec![("voicechat:request_secret".into(), 20i32.to_be_bytes().to_vec())]);
        voice().session.as_mut().unwrap().next_ask = Instant::now();
        let t = tick(Some(world("play.example.net")));
        assert_eq!(t.payloads[0].1, 20i32.to_be_bytes().to_vec());
        assert!(!payload("minecraft:brand", b""));
        let t = tick(None);
        assert!(t.payloads.is_empty());
        assert!(voice().session.is_none());
    }

    #[test]
    fn shows_other_players_groups() {
        use buf::Writer;
        let _serial = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
        tick(None);
        let mut w = world("groups.example.net");
        w.players = vec![(0xA, [0.0, 65.62, 10.0]), (0xB, [3.0, 65.62, 12.0])];
        tick(Some(w));
        // As a 2.6 server sends them: a secret, the groups, then the states.
        let mut secret = Writer::new();
        secret.raw(&[1; 16]).i32(24454).uuid(0xC).u8(0).i32(1275);
        secret.raw(&48f64.to_be_bytes()).i32(1000).bool(true).utf("127.0.0.1").bool(false);
        {
            let mut v = voice();
            let s = v.session.as_mut().unwrap();
            s.secret = Some(Secret::parse(&secret.finish()).unwrap());
        }
        for (id, name) in [(0x61u128, "Builders"), (0x62, "Miners")] {
            let mut g = Writer::new();
            g.uuid(id).utf(name).bool(false).bool(true).bool(false).i16(0);
            assert!(payload("voicechat:add_group", &g.finish()));
        }
        let mut states = Writer::new();
        states.i32(3);
        for (id, name, group) in [(0xAu128, "Alex", 0x61u128), (0xB, "Bea", 0x62), (0xC, "Me", 0x61)] {
            states.bool(false).bool(false).uuid(id).utf(name).bool(true).uuid(group);
        }
        assert!(payload("voicechat:states", &states.finish()));
        let mut joined = Writer::new();
        joined.bool(true).uuid(0x61).bool(false);
        payload("voicechat:joined_group", &joined.finish());

        let project = |p: [f64; 3]| (p[2] > 0.0).then(|| [-p[0] / p[2] / 2.0, (p[1] - 65.62) / p[2]].map(|v| v as f32));
        let camera = labels::Camera { pos: [0.0, 65.62, 0.0], project: &project };
        let shown = group_labels(&camera, [400.0, 200.0]);
        let texts: Vec<_> = shown.iter().map(|l| (l.text.as_str(), l.rgb)).collect();
        assert_eq!(texts, vec![("[Miners]", 0xFFFF55), ("[Builders]", 0x55FF55)]);
        let list = command("vc groups").unwrap();
        assert_eq!(list, vec!["Builders (yours): Alex, Me", "Miners: Bea"]);
        *voice().shared.status.lock().unwrap() = Status::Connected;
        assert_eq!(overlay(true, true).members.iter().map(|m| m.0).collect::<Vec<_>>(), vec![0xA, 0xC]);
        assert_eq!(overlay(false, true).members.iter().map(|m| m.0).collect::<Vec<_>>(), vec![0xA]);
        voice().menu_action(ui::Action::GroupHud);
        assert!(overlay(true, true).members.is_empty());
        voice().menu_action(ui::Action::GroupHud);
        // The menu: a password group asks for its password, then joins.
        {
            let mut v = voice();
            let s = v.session.as_mut().unwrap();
            s.groups.get_mut(&0x62).unwrap().has_password = true;
        }
        *voice().shared.status.lock().unwrap() = Status::Connected;
        menu_open(Some('v'));
        let measure = |t: &str| t.len() as f32 * 6.0;
        let keys = vec![("Push to talk".to_owned(), key_label(DEFAULT_PTT))];
        {
            let mut v = voice();
            *v.shared.status.lock().unwrap() = Status::Connected;
            v.session.as_mut().unwrap().group = None;
            v.switch_page(ui::Page::Groups);
        }
        let draws = menu_draw([480.0, 270.0], [0.0, 0.0], &measure, keys.clone());
        let has = |d: &[ui::Draw], want: &str| d.iter().any(|d| matches!(d, ui::Draw::Text(t, ..) if t == want));
        assert!(has(&draws, "Join or Create Group") && has(&draws, "Miners") && has(&draws, "Builders"));
        let join = voice().menu.hit_rect(&ui::Action::Join(0x62)).unwrap();
        tick(Some(world("groups.example.net")));
        menu_click([join[0] + 1.0, join[1] + 1.0]);
        assert_eq!(voice().menu.joining, Some(0x62));
        assert_eq!(voice().menu.page, ui::Page::Password);
        for c in "hunter2".chars() {
            menu_char(c);
        }
        menu_key("key.keyboard.enter", false, DEFAULT_MENU);
        let t = tick(Some(world("groups.example.net")));
        assert_eq!(
            t.payloads,
            vec![proto::join_group(0x62, Some("hunter2"))].into_iter().map(|(c, d)| (c.to_owned(), d)).collect::<Vec<_>>()
        );
        {
            let mut v = voice();
            v.switch_page(ui::Page::Create);
            v.menu.name = "Group One".into();
            v.menu.password = "local".into();
            v.menu.kind = 2;
            v.menu_action(ui::Action::Create);
            v.menu_action(ui::Action::Leave);
        }
        let group_packets = tick(Some(world("groups.example.net"))).payloads;
        assert_eq!(
            group_packets,
            [proto::create_group("Group One", Some("local"), 2), proto::leave_group()]
                .into_iter()
                .map(|(k, d)| (k.to_owned(), d))
                .collect::<Vec<_>>()
        );
        menu_key("key.keyboard.escape", false, DEFAULT_MENU);
        assert!(menu_take_close() && !menu_is_open());
        tick(None);
    }

    #[test]
    fn settings_round_trip_and_read_the_old_words() {
        let s = Settings { mode: Mode::Voice, volume: 125, protocol: Protocol::V27, muted: true, ..Settings::default() };
        let stored: HashMap<_, _> = s.stored().into_iter().collect();
        assert_eq!(Settings::load(&|k| stored.get(k).cloned()), s);
        // As 1.x kept them.
        let old = HashMap::from([("mode", "voice"), ("protocol", "2.6"), ("volume", "75"), ("hud", "false")]);
        let back = Settings::load(&|k| old.get(k).map(|v| v.to_string()));
        assert_eq!((back.mode, back.volume, back.protocol, back.hud), (Mode::Voice, 75, Protocol::V26, false));
    }

    #[test]
    fn old_words_are_kept_again_as_the_settings_page_reads_them() {
        let _serial = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
        tick(None);
        let mut kept = HashMap::from([("mode".to_owned(), "voice".to_owned()), ("protocol".into(), "auto".into())]);
        load(&|k| kept.get(k).cloned());
        let store = tick(None).store;
        assert_eq!(store, vec![("mode".to_owned(), "1".to_owned()), ("protocol".into(), "0".into())]);
        kept.extend(store);
        load(&|k| kept.get(k).cloned());
        assert!(tick(None).store.is_empty());
        load(&|_| None);
        assert!(tick(None).store.is_empty(), "defaults are not written out");
    }

    #[test]
    fn automatic_asks_with_the_version_that_answered_before() {
        let _serial = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
        tick(None);
        load_servers("new.example.net_25570 21\nbroken\nother.example.net 99\n");
        let ask = |address: &str| {
            tick(Some(world(address)));
            voice().session.as_mut().unwrap().next_ask = Instant::now();
            tick(Some(world(address))).payloads
        };
        assert_eq!(ask("New.example.net:25570"), vec![("voicechat:request_secret".into(), 21i32.to_be_bytes().to_vec())]);
        assert_eq!(ask("other.example.net"), vec![("voicechat:request_secret".into(), 20i32.to_be_bytes().to_vec())]);
        assert_eq!(servers_text(&voice().servers), "new.example.net_25570 21\n");
        tick(None);
    }

    #[test]
    fn payloads_the_connection_refused_go_first_and_only_to_their_server() {
        let _serial = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
        tick(None);
        let first = tick(Some(world("a.example.net"))).payloads;
        assert_eq!(first[0].0, "minecraft:register");
        unsent(first.clone());
        voice().send(proto::leave_group());
        let again = tick(Some(world("a.example.net"))).payloads;
        assert_eq!((&again[..1], again[1].0.as_str()), (&first[..], "voicechat:leave_group"));
        unsent(again);
        let other = tick(Some(world("b.example.net"))).payloads;
        assert_eq!(other, first);
        tick(None);
    }

    #[test]
    fn names_bindings_as_the_menu_shows_them() {
        assert_eq!(binding_label("key.keyboard.caps.lock", 0), "Caps Lock");
        assert_eq!(binding_label("key.keyboard.v", 3), "Ctrl + Shift + V");
        assert_eq!(binding_label("key.keyboard.unknown", 0), "not bound");
    }
}
