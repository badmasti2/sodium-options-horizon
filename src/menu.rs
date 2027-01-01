use crate::{
    ID, Installed, Request,
    catalog::{DH, GROUPS, Kind, RAIL, Row},
};
use mod_api::{ClientHost, DrawContext};
use std::{collections::BTreeMap, time::Instant};

type Point = [f32; 2];
#[derive(Clone, Copy, Default)]
pub(super) struct Rect(f32, f32, f32, f32);
impl Rect {
    pub(super) fn contains(self, [x, y]: Point) -> bool {
        x >= self.0 && y >= self.1 && x < self.0 + self.2 && y < self.1 + self.3
    }
    fn data(self) -> [f32; 4] {
        [self.0, self.1, self.2, self.3]
    }
    fn right(self) -> f32 {
        self.0 + self.2
    }
    fn bottom(self) -> f32 {
        self.1 + self.3
    }
    fn intersect(self, other: Self) -> Self {
        let x = self.0.max(other.0);
        let y = self.1.max(other.1);
        Self(
            x,
            y,
            (self.right().min(other.right()) - x).max(0.),
            (self.bottom().min(other.bottom()) - y).max(0.),
        )
    }
}
#[derive(Clone, Copy)]
enum Action {
    Tab(usize, usize),
    Header(usize),
    Control(Row),
    Search,
    Clear,
    Apply,
    Undo,
    Done,
    Track(usize),
    Select(usize),
    Toggle(usize),
    Defaults,
    Debug(DebugAction),
    CurveGrid(Rect),
    CurveReset,
    CurveSlot(usize),
    CurveClose(bool),
    Configure(usize),
    Preview,
    Filter,
    Folder,
    Link(&'static str),
    CoffeeOff,
    Go(&'static str),
    Fov,
    Distant,
    Lod(usize, bool),
    Advanced,
    LodDone(bool),
    Pack(usize),
    Shaders,
    PickPack(Option<&'static str>),
    Back,
}
#[derive(Clone, Copy)]
struct Target {
    rect: Rect,
    action: Action,
}
#[derive(Clone, Copy, Default)]
struct Scroll {
    motion: crate::features::ScrollMotion,
    view: Rect,
    total: f32,
    pos: f64,
}
impl Scroll {
    fn limit(self) -> f32 {
        (self.total - self.view.3).max(0.)
    }
    fn offset(self) -> f32 {
        self.pos.trunc() as f32
    }
    fn set(&mut self, v: f64) {
        self.motion = Default::default();
        self.pos = v.clamp(0., self.limit() as f64)
    }
    fn layout(&mut self, view: Rect, total: f32) {
        self.view = view;
        self.total = total;
        self.pos = self.motion.step(self.pos, self.limit() as f64)
    }
    fn track(self) -> Rect {
        Rect(self.view.right() - 11., self.view.1, 10., self.view.3)
    }
    fn thumb(self) -> Rect {
        let t = self.track();
        let over = (self.pos - self.pos.clamp(0., self.limit() as f64)).abs() as f32;
        let len =
            ((t.3 * t.3 / self.total.max(1.)).floor() * (1. - (over / 100.).min(0.85))).max(5.);
        Rect(
            t.0 + 2.,
            t.1 + 2.
                + (self.offset().clamp(0., self.limit()) * (t.3 - len) / self.limit().max(1.))
                    .floor(),
            6.,
            len - 4.,
        )
    }
}
#[derive(Clone, Copy)]
enum Drag {
    Point(usize, Rect),
    Slider(Row, Rect),
    Scroll(usize, f32),
    Fov(Rect),
}

#[derive(Default)]
pub(super) struct Menu {
    pub(super) page: &'static str,
    pub(super) bypass: bool,
    pub(super) recovery: Option<Rect>,
    pub(super) pending: Request,
    pub(super) values: BTreeMap<String, String>,
    pub(super) query: String,
    pub(super) error: String,
    pub(super) read_preferences: bool,
    pub(super) installed: Vec<Installed>,
    fallback_icons: Vec<Option<mod_api::ItemKey>>,
    pub(super) title_row: Option<(f32, bool)>,
    pub(super) pause_button: Option<[f32; 4]>,
    title_hits: Vec<(Rect, &'static str)>,
    pub(super) title_click: Option<&'static str>,
    reset_focus: Option<bool>,
    reset_since: Option<Instant>,
    pub(super) shaders: Shaders,
    debug_ui: DebugEditor,
    curve: Option<CurveEditor>,
    mod_filter: u8,
    advanced: bool,
    radius: Option<String>,
    saved_clouds: Option<String>,
    edits: BTreeMap<&'static str, String>,
    hits: Vec<Target>,
    scroll: [Scroll; 2],
    drag: Option<Drag>,
    pub(super) group: usize,
    pub(super) tab: usize,
    collapsed: u64,
    from_mods: bool,
    pub(super) jump: Option<usize>,
    picked: usize,
    focus: bool,
    search_match: usize,
    hovered: Option<(&'static str, Instant)>,
    start: Option<Instant>,
    saved_lod: Option<String>,
}
impl Menu {
    pub(super) fn close(&mut self) {
        self.on_page("");
        self.pending = Request::default();
        self.jump = None;
        self.from_mods = false;
        self.advanced = false;
        self.radius = None;
    }
    pub(super) fn on_page(&mut self, page: &'static str) {
        self.page = page;
        self.recovery = None;
        self.reset_focus = None;
        self.curve = None;
        self.reset_since = (page == "reset_keys").then(Instant::now);
        self.query.clear();
        self.focus = false;
        self.search_match = 0;
        self.drag = None;
        self.hits.clear();
        self.error.clear();
        self.edits.clear();
        self.scroll = [Scroll::default(); 2];
        self.bypass = match page {
            "mods" => !crate::features::enabled("mod_menu"),
            "video" => self.jump.is_none() && !crate::features::enabled("sodium"),
            "iris" => !crate::features::enabled("iris"),
            _ => false,
        };
        self.hovered = None;
        self.advanced = false;
        self.radius = None;
        if page == "video" {
            self.from_mods = self.jump.is_some();
            self.group = self.jump.take().unwrap_or(0);
            if self.group == crate::catalog::DEBUG {
                self.debug_ui = DebugEditor::default();
            }
            // The Mod Menu gear opens Iris settings. The Shader Packs tab still opens the picker.
            self.tab = usize::from(self.group == 4);
            self.collapsed &= !(1 << self.group);
        }
        if page == "mods" {
            self.picked = usize::MAX;
        }
        if page == "iris" {
            self.shaders = Shaders::default();
        }
        self.pending.refresh = matches!(page, "mods" | "video" | "main" | "iris");
        self.read_preferences = true;
    }
    pub(super) fn open_group(&mut self, group: usize) {
        self.jump = Some(group);
        self.pending.go = Some("video");
    }
    pub(super) fn receive(&mut self, v: &str, g: &str, x: &str, mods: Vec<Installed>) {
        self.installed = mods;
        self.values.retain(|k, _| k.starts_with("m."));
        // Horizon omits the automatic override from its serialized settings.
        self.values
            .insert("g.forceGpuCulling".into(), "auto".into());
        for (prefix, source) in [("v.", v), ("g.", g), ("x.", x)] {
            for (key, value) in source.lines().filter_map(|line| line.split_once(':')) {
                if !key.is_empty() && !key.starts_with("key_") {
                    // OptionsFile serializes cloud names as JSON strings.
                    // Its live setter expects the unquoted choice.
                    let value = if key == "renderClouds" {
                        value.trim_matches('"')
                    } else {
                        value
                    };
                    self.values
                        .insert(format!("{prefix}{key}"), value.to_owned());
                }
            }
        }
        self.read_preferences = true;
    }
    fn get(&self, key: &str) -> &str {
        let raw=self.edits.get(key).or_else(||self.values.get(key)).map(String::as_str).unwrap_or("");
        if key=="x.betterGrass" && raw=="fancy" && self.get("m.grass_simple")=="true" {
            "simple"
        } else {raw}
    }
    fn on(&self, key: &str) -> bool {
        match key {
            "m.colors" | "m.icons" | "m.collapse" | "m.shift" | "m.tips" | "m.show_all"
            | "m.coffee"
                if self.get("m.reeses") == "false" && self.page == "video" && self.group != 7 =>
            {
                false
            }
            "grass" => !matches!(self.get("x.betterGrass"), "" | "off"),
            "lod" => self.get("g.lodDistance").parse::<u32>().unwrap_or(0) > 0,
            _ => self.get(key) == "true",
        }
    }
    fn visible_group(&self, group: usize) -> bool {
        let key = GROUPS[group].switch;
        (self.from_mods && group == self.group) || self.get(key).is_empty() || self.on(key)
    }
    fn toggle_group(&mut self, group: usize) {
        let key = GROUPS[group].switch;
        let enable = !self.on(key);
        match key {
            "lod" => {
                if enable {
                    self.edits.remove("m.lod_memory");
                }
                if !enable {
                    self.saved_lod = Some(self.get("g.lodDistance").into());
                    self.put("m.lod_memory", self.get("g.lodDistance").into());
                }
                let radius = self
                    .saved_lod
                    .as_deref()
                    .unwrap_or_else(|| self.get("m.lod_memory"))
                    .parse::<u32>()
                    .ok()
                    .filter(|n| *n > 0)
                    .unwrap_or(128);
                self.put("g.lodDistance", if enable { radius } else { 0 }.to_string());
            }
            "grass" => {
                let modes = ["auto", "fast", "fancy", "simple"];
                if !enable {
                    let old = modes
                        .iter()
                        .position(|v| *v == self.get("x.betterGrass"))
                        .unwrap_or(0);
                    self.put("m.grass_memory", old.to_string());
                }
                let old = self
                    .get("m.grass_memory")
                    .parse::<usize>()
                    .unwrap_or(0)
                    .min(3);
                if enable {
                    self.edits.remove("m.grass_memory");
                }
                self.put(
                    "x.betterGrass",
                    if enable { modes[old] } else { "off" }.into(),
                );
            }
            _ => self.put(key, enable.to_string()),
        }
    }
    fn restore_page(&mut self) {
        for row in GROUPS[self.group].tabs[self.tab].1 {
            if let Some(name) = row.key.strip_prefix("m.")
                && let Some(value) = crate::preference_default(name)
            {
                self.put(row.key, value);
            }
        }
    }
    fn available(&self, row: Row) -> bool {
        match row.key {
            "lod" => true,
            "m.etf_prevent_base" if self.get("m.etf_random") == "false" => false,
            "m.etf_always_e" if self.get("m.etf_emissive") == "false" => false,
            "m.wheel_pushback" if self.get("m.wheel_bounce") == "false" => false,
            "m.wheel_count" if self.get("m.wheel_scale") == "1" => false,
            "open_zoom" | "open_replay" | "open_voice" | "open_jei" => crate::panel::Panel::from_menu(row.key).is_some(),
            "g.greedyMeshing" if self.on("v.ao") || self.get("v.biomeBlendRadius") != "0" => false,
            _ => matches!(row.kind, Kind::Link(_)) || self.values.contains_key(row.key),
        }
    }
    fn put(&mut self, key: &'static str, mut value: String) {
        // Java Fast is Horizon's neighbour test without curved transitions.
        // Preserve Horizon's persisted names, including its unconditional Fast.
        if key=="x.betterGrass" {
            let simple=value=="simple";
            if self.on("m.grass_simple")!=simple { self.put("m.grass_simple",simple.to_string()); }
            if simple {value="fancy".into();}
        }
        self.error.clear();
        if self.values.get(key) == Some(&value) {
            self.edits.remove(key);
        } else {
            self.edits.insert(key, value);
        }
    }
    fn number(&self, r: Row) -> i32 {
        let n = self.get(r.key).parse::<f64>().unwrap_or_default();
        if matches!(
            r.key,
            "v.gamma"
                | "v.entityDistanceScaling"
                | "v.chatHeightFocused"
                | "v.chatHeightUnfocused"
                | "v.chatLineSpacing"
                | "v.chatWidth"
                | "v.chatOpacity"
                | "v.chatScale"
        ) {
            (n * 100.).round() as i32
        } else {
            n.round() as i32
        }
    }
    fn set_number(&mut self, r: Row, n: i32) {
        if let Kind::Range(min, max, _, _) = r.kind {
            let n = n.clamp(min, max);
            let value = if matches!(
                r.key,
                "v.gamma"
                    | "v.entityDistanceScaling"
                    | "v.chatHeightFocused"
                    | "v.chatHeightUnfocused"
                    | "v.chatLineSpacing"
                    | "v.chatWidth"
                    | "v.chatOpacity"
                    | "v.chatScale"
            ) {
                (n as f64 / 100.).to_string()
            } else {
                n.to_string()
            };
            self.put(r.key, value);
        }
    }
    fn change(&mut self, r: Row, back: bool) {
        if !self.available(r) {
            return;
        }
        match r.kind {
            Kind::Check => {
                let val = !self.on(r.key);
                if val && matches!(r.key, "m.debug_tps" | "m.debug_ping") {
                    self.put(
                        if r.key == "m.debug_tps" {
                            "m.debug_ping"
                        } else {
                            "m.debug_tps"
                        },
                        "false".into(),
                    );
                }
                match r.key {
                    "lod" => self.toggle_group(DH),
                    _ => self.put(r.key, val.to_string()),
                }
            }
            Kind::Range(_, _, step, _) => {
                self.set_number(r, self.number(r) + if back { -step } else { step })
            }
            Kind::Choice(items) => {
                let index = items
                    .iter()
                    .position(|(v, _)| *v == self.get(r.key))
                    .unwrap_or(0);
                let delta = if back { items.len() - 1 } else { 1 };
                self.put(r.key, items[(index + delta) % items.len()].0.to_owned());
            }
            Kind::Link("graphics") => self.bypass = true,
            Kind::Link(page) => self.pending.go = Some(page),
        }
    }
    fn apply(&mut self, host: &dyn ClientHost) {
        for (key, value) in std::mem::take(&mut self.edits) {
            if let Some(name) = key.strip_prefix("m.") {
                self.pending.refresh_chat |= name == "chat_heads" || name.starts_with("head_");
                self.pending.history |= matches!(name, "more_chat_history" | "history_size");
                // Staged models and atlases outlive the preference. Reload once per Apply.
                self.pending.reload_packs |= matches!(
                    name.split('_').next(),
                    Some("emf" | "etf" | "animatica" | "anim" | "continuity" | "ctm" | "fusion")
                ) || (name.starts_with("grass_") && name != "grass_memory");
                host.set_setting(ID, name, &value);
                crate::leaves::apply_setting(host, name, &value);
                if let Ok(n) = value.parse::<i32>() {
                    crate::features::set_number(name, n);
                } else {
                    crate::features::update(name, value == "true");
                }
                self.values.insert(key.to_string(), value);
            } else {
                self.pending.edits.push((key, value));
            }
        }
        self.pending.refresh = true;
        self.error.clear();
    }
    fn target(&self, p: Point) -> Option<Target> {
        self.hits.iter().rev().copied().find(|h| h.rect.contains(p))
    }
    fn add(&mut self, rect: Rect, action: Action) {
        self.hits.push(Target { rect, action });
    }
    fn choose(&mut self, group: usize, tab: usize) {
        self.group = group;
        self.tab = tab;
        self.collapsed &= !(1 << group);
        self.scroll[1].set(0.);
        self.hovered = None;
    }
    fn configure(&mut self, n: usize) {
        if n < GROUPS.len() {
            self.open_group(n);
        } else if let Some(entry) = self.installed.get(n - GROUPS.len()) {
            if entry.config {
                self.pending.open_config = Some(entry.id.clone());
            } else {
                self.bypass = true;
            }
        }
    }
    pub(super) fn press(&mut self, host: &dyn ClientHost, p: Point, right: bool) {
        if (self.page == "reset_keys" && (right || self.pending.go.is_some()))
            || (self.page == "iris" && right)
        {
            return;
        }
        self.focus = false;
        let Some(Target { rect, action }) = self.target(p) else {
            return;
        };
        if self.radius.is_some()
            && !matches!(action, Action::Lod(1, _) | Action::LodDone(false))
            && !self.finish_radius()
        {
            return;
        }
        match action {
            Action::Debug(a) => self.debug_press(host, a),
            Action::CurveGrid(grid) => self.curve_click(grid,p,right),
            Action::CurveReset => {
                if let Some(editor)=self.curve.as_mut() { editor.points.clear(); }
            }
            Action::CurveSlot(i) => {
                if let Some(editor)=self.curve.as_mut() {
                    editor.preview=Some((editor.slot, Instant::now()));
                    editor.slot=i;
                }
            }
            Action::CurveClose(save) => self.leave_curve(host,save),
            Action::Control(row) if matches!(row.kind, Kind::Link("swap_curve")) => {
                self.curve=Some(CurveEditor{
                    points:curve::points(),slot:0,preview:None,
                    item:mod_api::Identifier::parse("minecraft:cobblestone").ok().and_then(|key|host.item_key(&key))
                });
                self.hits.clear();
            }
            Action::Toggle(n) if !right => {
                if self.picked != n {
                    self.picked = n;
                    self.scroll[1].set(0.);
                }
                self.toggle_group(n);
                self.apply(host);
            }
            Action::Toggle(_) => return,
            Action::Defaults => self.restore_page(),
            Action::CoffeeOff => {
                host.set_setting(ID, "coffee", "false");
                self.values.insert("m.coffee".into(), "false".into());
            }
            Action::Link(url) => {
                if !host.open_url(url) {
                    self.error = "Browser links unavailable".into();
                }
            }
            Action::Preview => self.shaders.hidden = !self.shaders.hidden,
            Action::Folder => self.pending.go = Some("mod_folder"),
            Action::Filter if right => self.bypass = true,
            Action::Filter => {
                self.mod_filter = (self.mod_filter + 1) % 5;
                self.scroll[0].set(0.);
            }
            Action::Go("reset_all") if !self.reset_ready() => return,
            Action::Go(id) => self.pending.go = Some(id),
            Action::Fov => {
                self.drag = Some(Drag::Fov(rect));
                self.drag_to(p);
                return;
            }
            Action::Distant => self.open_group(DH),
            Action::Lod(i, reset) => self.lod_change(i, reset, right),
            Action::Advanced => {
                self.advanced = true;
                self.scroll[1].set(0.);
            }
            Action::LodDone(save) => self.leave_lod(host, save),
            Action::Pack(i) => {
                self.shaders.selected = Some(i);
                self.shaders.enabled = true;
            }
            Action::Shaders => self.shaders.enabled = !self.shaders.enabled,
            Action::PickPack(dest) => self.choose_shader(dest),
            Action::Search => {
                self.focus = true;
                if right {
                    self.query.clear();
                    self.filter();
                }
                return;
            }
            Action::Clear => {
                self.query.clear();
                self.filter();
            }
            Action::Tab(DH, _) | Action::Header(DH) if self.edits.is_empty() => {
                self.choose(DH, 0);
                self.from_mods = true;
                self.query.clear();
                self.focus = false;
            }
            Action::Tab(4, 0) | Action::Header(4) if self.edits.is_empty() => {
                self.pending.go = Some("shader_packs")
            }
            Action::Header(g) => {
                if GROUPS[g].tabs.len() == 1 || g != self.group || !self.on("m.collapse") {
                    self.choose(g, 0)
                } else {
                    self.collapsed ^= 1 << g;
                }
            }
            Action::Tab(g, t) => self.choose(g, t),
            Action::Control(row) => {
                if matches!(row.kind, Kind::Range(..)) {
                    let slider = Rect(rect.right() - 96., rect.1, 90., rect.3);
                    if p[0] >= slider.0 - 3. && p[0] <= slider.right() + 3. {
                        self.drag = Some(Drag::Slider(row, slider));
                        self.drag_to(p);
                    }
                    return;
                }
                self.change(row, right);
            }
            Action::Track(index) => {
                let thumb = self.scroll[index].thumb();
                self.drag = Some(Drag::Scroll(
                    index,
                    if thumb.contains(p) {
                        p[1] - thumb.1
                    } else {
                        thumb.3 / 2.
                    },
                ));
                self.drag_to(p);
                return;
            }
            Action::Apply => self.apply(host),
            Action::Undo => {
                self.edits.clear();
                self.error.clear();
            }
            Action::Done => self.pending.go = Some("back"),
            Action::Select(n) => {
                self.picked = n;
                self.scroll[1].set(0.);
            }
            Action::Configure(n) => self.configure(n),
            Action::Back => {
                self.query.clear();
                self.filter();
                self.choose(0, 0);
            }
        }
        self.pending.click = true;
    }
    pub(super) fn drag_to(&mut self, p: Point) {
        match self.drag {
            Some(Drag::Point(i, grid)) => {
                if let Some(editor)=self.curve.as_mut() {
                    editor.drag(grid,i,p);
                }
            }
            Some(Drag::Fov(b)) => {
                let f = ((p[0] - b.0 - 4.) / (b.2 - 8.)).clamp(0., 1.);
                self.put("v.fov", (((f * 80.).round() - 40.) / 40.).to_string());
            }
            Some(Drag::Slider(row, rect)) => {
                if let Kind::Range(min, max, step, _) = row.kind {
                    let fraction = ((p[0] - rect.0) / rect.2).clamp(0., 1.);
                    self.set_number(
                        row,
                        min + (fraction * ((max - min) / step) as f32).round() as i32 * step,
                    );
                }
            }
            Some(Drag::Scroll(index, grab)) => {
                let s = &mut self.scroll[index];
                let length = (s.view.3 - s.thumb().3 - 4.).max(1.);
                s.set(((p[1] - s.view.1 - grab - 2.) / length * s.limit()) as f64);
            }
            None => {}
        }
    }
    pub(super) fn release(&mut self, p: Point) {
        self.drag_to(p);
        if matches!(self.drag, Some(Drag::Fov(_))) {
            // options.txt stores a normalized float. The live option takes whole degrees.
            if let Some(value) = self.edits.remove("v.fov")
                && let Ok(f) = value.parse::<f32>()
            {
                let degrees = (70. + 40. * f).round();
                self.pending.edits.push(("v.fov", degrees.to_string()));
            }
            self.pending.refresh = true;
            self.pending.click = true;
        }
        if matches!(self.drag, Some(Drag::Slider(..))) {
            self.pending.click = true;
        }
        self.drag = None;
    }
    pub(super) fn wheel(&mut self, p: Point, delta: f64, shift: bool) {
        if self.curve.is_some() || !delta.is_finite() || (self.page == "iris" && self.shaders.hidden) {
            return;
        }
        if shift
            && self.on("m.shift")
            && let Some(Target {
                rect,
                action: Action::Control(r),
            }) = self.target(p)
            && matches!(r.kind, Kind::Range(..))
            && p[0] >= rect.right() - 96.
        {
            for _ in 0..(delta.abs() as u32).min(100) {
                self.change(r, delta < 0.);
            }
            return;
        }
        let speed = if self.page == "mods" {
            17.
        } else if self.page == "iris" {
            10.
        } else if self.group >= RAIL {
            12.
        } else {
            6.
        };
        let smooth = self.on("m.scroll") && self.on("m.smooth_scrolling") && !self.on("m.reduced");
        for scroll in &mut self.scroll {
            if scroll.view.contains(p) {
                if smooth && scroll.limit() > 0. && delta.abs() * speed >= 0.8 {
                    scroll.motion.wheel(-delta * speed);
                } else {
                    scroll.set(scroll.pos - delta * speed);
                }
                self.hovered = None;
                break;
            }
        }
    }
    fn matches(&self, g: usize, t: usize, r: Row) -> bool {
        if self.query.is_empty() {
            return true;
        }
        let words = format!(
            "{} {} {} {}",
            GROUPS[g].name, GROUPS[g].tabs[t].0, r.name, r.key
        )
        .to_lowercase();
        self.query
            .split_whitespace()
            .all(|q| words.contains(&q.to_lowercase()))
    }
    fn results(&self) -> Vec<(usize, usize)> {
        let mut out = Vec::new();
        for (g, group) in GROUPS.iter().enumerate() {
            if !self.visible_group(g) {
                continue;
            }
            for (t, &(_, rows)) in group.tabs.iter().enumerate() {
                if rows.iter().any(|&r| self.matches(g, t, r)) {
                    out.push((g, t));
                }
            }
        }
        out
    }
    pub(super) fn filter(&mut self) {
        self.focus = true;
        self.search_match = 0;
        self.scroll[0].set(0.);
        self.scroll[1].set(0.);
        if self.page == "video" {
            let (g, t) = self.results().first().copied().unwrap_or((0, 0));
            self.choose(g, t);
        }
    }
    pub(super) fn key(&mut self, host: &dyn ClientHost, key: &str, flags: u32) {
        let key = key.strip_prefix("key.keyboard.").unwrap_or(key);
        if self.curve.is_some() {
            match key {
                "escape" => self.leave_curve(host, false),
                "enter" | "keypad.enter" => self.leave_curve(host, true),
                _ => {}
            }
            return;
        }
        if self.in_debug_menu() {
            self.debug_key(host, key, flags);
            return;
        }
        if self.page == "reset_keys" {
            self.reset_key(key);
            return;
        }
        if key == "tab" && self.page == "main" {
            self.bypass = true;
            return;
        }
        if self.is_lod() {
            match key {
                "escape" if self.radius.is_some() => {
                    self.radius = None;
                    self.error.clear();
                }
                "escape" => self.leave_lod(host, false),
                "backspace" => {
                    if let Some(text) = &mut self.radius {
                        if flags & 2 != 0 {
                            text.clear()
                        } else {
                            text.pop();
                        }
                    }
                }
                "enter" | "keypad.enter" => {
                    self.finish_radius();
                }
                _ => {}
            }
            return;
        }
        if self.page == "iris" {
            self.iris_key(key);
            return;
        }
        match key {
            "escape" => {
                if !self.query.is_empty() {
                    self.query.clear();
                    self.filter();
                    self.focus = false;
                } else {
                    self.edits.clear();
                    self.pending.go = Some("back");
                }
            }
            "backspace" => {
                if flags & 2 != 0 {
                    self.query.clear();
                } else {
                    self.query.pop();
                }
                self.filter();
            }
            "f" if flags & 2 != 0 => self.focus = true,
            "space" if self.page == "mods" && !self.focus && self.picked < GROUPS.len() => {
                self.toggle_group(self.picked);
                self.apply(host);
                self.pending.click = true;
            }
            "enter" | "keypad.enter" => {
                if self.page == "mods" {
                    self.configure(self.picked);
                } else if !self.query.is_empty() {
                    let items = self.results();
                    if !items.is_empty() {
                        self.search_match = (self.search_match
                            + if flags & 1 != 0 { items.len() - 1 } else { 1 })
                            % items.len();
                        let (g, t) = items[self.search_match];
                        self.choose(g, t);
                    }
                } else if !self.edits.is_empty() {
                    self.apply(host);
                } else {
                    self.pending.go = Some("back");
                }
                self.pending.click = true;
            }
            "up" | "down" | "page.up" | "page.down" => {
                let i = if self.page == "mods" { 0 } else { 1 };
                let scroll = &mut self.scroll[i];
                let step = if key.starts_with("page") {
                    scroll.view.3 as f64
                } else {
                    18.
                };
                scroll.set(scroll.pos + if key.ends_with("up") { -step } else { step });
            }
            _ => {}
        }
    }
}

const WHITE: u32 = 0xffffffff;
const GREY: u32 = 0xffaaaaaa;
const HOVER: u32 = 0xe0000000;
const TAB: u32 = 0x90000000;
const HEADER: u32 = 0xbe000000;
const NORMAL: u32 = 0x40000000;
const ACCENT: u32 = 0xff94e4d3;
fn fill(d: &mut dyn DrawContext, r: Rect, c: u32) {
    d.fill(r.data(), c)
}
fn border(d: &mut dyn DrawContext, r: Rect, c: u32) {
    let Rect(x, y, w, h) = r;
    for q in [
        Rect(x, y, w, 1.),
        Rect(x, y + h - 1., w, 1.),
        Rect(x, y, 1., h),
        Rect(x + w - 1., y, 1., h),
    ] {
        fill(d, q, c);
    }
}
fn caption(d: &mut dyn DrawContext, text: &str, r: Rect, c: u32) {
    let x = (r.0 + (r.2 - d.text_width(text)) / 2.).floor();
    d.text(text, [x, (r.1 + (r.3 - 8.) / 2.).floor()], c, false);
}
fn crop(d: &mut dyn DrawContext, text: &str, room: f32) -> String {
    if d.text_width(text) <= room {
        return text.to_owned();
    }
    let mut s = String::new();
    let max = room - d.text_width("...");
    let mut width = 0.;
    for ch in text.chars() {
        width += d.text_width(ch.encode_utf8(&mut [0; 4]));
        if width > max {
            break;
        }
        s.push(ch);
    }
    s.push_str("...");
    s
}
impl Menu {
    pub(super) fn resolve_icons(&mut self, host: &dyn ClientHost) {
        self.fallback_icons = GROUPS
            .iter()
            .map(|group| {
                // Resolve artwork from the player's own game when no project icon is bundled.
                let name = match group.sprite {
                    "sodium" => "minecraft:sea_lantern",
                    "jei" => "minecraft:crafting_table",
                    "sound_physics" => "minecraft:note_block",
                    "presence_footsteps" => "minecraft:leather_boots",
                    "armor" => "minecraft:diamond_chestplate",
                    "capes" => "minecraft:elytra",
                    "leaves" => "minecraft:oak_leaves",
                    "mount_hud" => "minecraft:saddle",
                    "fwa" => "minecraft:oak_door",
                    "xaero_minimap" => "minecraft:compass",
                    "world_map" => "minecraft:map",
                    "emf" => "minecraft:armor_stand",
                    "etf" => "minecraft:painting",
                    "appleskin_hzn" => "minecraft:apple",
                    "animatica" => "minecraft:clock",
                    "betterblockentities" => "minecraft:chest",
                    "continuity" => "minecraft:glass",
                    "iris" => "minecraft:amethyst_shard",
                    "moreculling" => "minecraft:oak_leaves",
                    "sodium-extra" => "minecraft:blaze_powder",
                    "skinlayers3d" => "minecraft:player_head",
                    "fusion" => "minecraft:prismarine_crystals",
                    "smoothscrollingrefurbished" => "minecraft:feather",
                    "smoothswapping" => "minecraft:hopper",
                    "chatanimation" => "minecraft:paper",
                    "easegui" => "minecraft:ender_eye",
                    "lambdabettergrass" => "minecraft:grass_block",
                    "chat_heads" => "minecraft:player_head",
                    "eatinganimationid" => "minecraft:apple",
                    "rrls" => "minecraft:clock",
                    "shulkerboxtooltip" => "minecraft:purple_shulker_box",
                    "visuality" => "minecraft:glowstone_dust",
                    "confirmresetkeys" => "minecraft:tripwire_hook",
                    "soulfired" => "minecraft:soul_campfire",
                    "betteradvancements" => "minecraft:golden_apple",
                    "betterstats" => "minecraft:writable_book",
                    "fancytoasts" => "minecraft:golden_apple",
                    "betterf3" => "minecraft:compass",
                    "fastquit" => "minecraft:oak_door",
                    "simple_datapacks" => "minecraft:knowledge_book",
                    "deleteworldstotrash" => "minecraft:chest_minecart",
                    "cherishedworlds" => "minecraft:nether_star",
                    "mousetweaks" => "minecraft:hopper",
                    "invmove" => "minecraft:leather_boots",
                    "status_effect_bars" => "minecraft:potion",
                    "sodiumdynamiclights" => "minecraft:lantern",
                    "morechathistory" => "minecraft:writable_book",
                    _ => return None,
                };
                host.item_key(&mod_api::Identifier::parse(name).ok()?)
            })
            .collect();
    }
    fn icon(&self, d: &mut dyn DrawContext, g: usize, x: f32, y: f32, sz: f32, colour: u32) {
        let info = &GROUPS[g];
        let id = format!("sodium_options:{}", info.sprite);
        let tint = matches!(g, 0 | 3 | 4 | 5 | 6).then_some(colour);
        if !d.sprite(
            &id,
            [0., 0., info.pixels, info.pixels],
            [x, y, sz, sz],
            tint,
        ) {
            if let Some(Some(key)) = self.fallback_icons.get(g)
                && d.item(*key, [x, y], sz)
            {
                return;
            }
            let first = info.name.get(0..1).unwrap_or("");
            caption(d, first, Rect(x, y, sz, sz), info.light);
        }
    }
}
fn line_wrap(d: &mut dyn DrawContext, text: &str, room: f32) -> Vec<String> {
    let mut result = Vec::new();
    let mut line = String::new();
    for word in text.split_whitespace().take(160) {
        let s = if line.is_empty() {
            word.to_string()
        } else {
            format!("{line} {word}")
        };
        if d.text_width(&s) > room && !line.is_empty() {
            result.push(line);
            line = word.to_string();
        } else {
            line = s;
        }
    }
    if !line.is_empty() {
        result.push(line);
    }
    result
}

impl Menu {
    fn button(
        &mut self,
        d: &mut dyn DrawContext,
        p: Point,
        rect: Rect,
        label: &str,
        action: Action,
        enabled: bool,
    ) {
        fill(
            d,
            rect,
            if enabled && rect.contains(p) {
                HOVER
            } else if enabled {
                TAB
            } else {
                NORMAL
            },
        );
        caption(d, label, rect, if enabled { WHITE } else { GREY });
        if enabled {
            self.add(rect, action);
        }
    }
    fn scrollbar(&mut self, d: &mut dyn DrawContext, index: usize) {
        let scroll = self.scroll[index];
        if scroll.limit() > 0. {
            border(d, scroll.track(), GREY);
            fill(d, scroll.thumb(), GREY);
            self.add(scroll.track(), Action::Track(index));
        }
    }
    fn search_box(&mut self, d: &mut dyn DrawContext, p: Point, b: Rect, placeholder: &str) {
        fill(
            d,
            b,
            if self.page == "mods" {
                0xff000000
            } else if self.focus {
                HOVER
            } else {
                TAB
            },
        );
        self.add(b, Action::Search);
        let inner = Rect(b.0 + 6., b.1, b.2 - 26., b.3);
        if d.push_clip(inner.data()).is_ok() {
            let y = b.1 + (b.3 - 8.) / 2.;
            if self.query.is_empty() && !self.focus {
                d.text(placeholder, [inner.0, y], 0xff404040, true);
            } else {
                let len = d.text_width(&self.query);
                let x = inner.0 - (len + 2. - inner.2).max(0.);
                d.text(&self.query, [x, y], WHITE, false);
                if self.focus
                    && self
                        .start
                        .is_some_and(|s| s.elapsed().as_millis() % 1000 < 500)
                {
                    fill(d, Rect(x + len, y - 1., 1., 10.), WHITE);
                }
            }
            let _ = d.pop_clip();
        }
        if !self.query.is_empty() {
            self.button(
                d,
                p,
                Rect(b.right() - 16., b.1 + 4., 12., 12.),
                "x",
                Action::Clear,
                true,
            );
        }
    }
    pub(super) fn paint(&mut self, d: &mut dyn DrawContext, p: Point) {
        self.start.get_or_insert_with(Instant::now);
        self.hits.clear();
        let [w, h] = d.size();
        if self.page == "iris" && self.shaders.hidden {
            self.preview_button(d, p, w, h);
            return;
        }
        d.blur_behind();
        fill(d, Rect(0., 0., w, h), 0x88000000);
        if self.page == "reset_keys" {
            self.confirm_reset(d, p, w, h);
            return;
        }
        if self.page == "main" {
            self.options(d, p, w, h);
            return;
        }
        if self.page == "iris" {
            self.iris(d, p, w, h);
            return;
        }
        if self.page == "mods" {
            self.mods(d, p, w, h);
            return;
        }
        if self.curve.is_some() {
            self.draw_curve(d, p, w, h);
            return;
        }
        if self.in_debug_menu() {
            self.debug_screen(d, p, w, h);
            return;
        }
        if self.is_lod() {
            self.lod(d, p, w, h);
            return;
        }
        let width = w;
        let x = ((w - width) / 2.).floor() + (width / 40.).floor();
        let y = (h / 8.).floor().max(27.);
        let width = width - (width / 20.).floor();
        let height = ((h / 4.).floor() * 3.).min(h - y - 26.).max(18.);
        let fy = y + height + 5.;
        let right = x + width;
        let dirty = !self.edits.is_empty();
        let coffee = self.on("m.coffee") && width >= 245.;
        self.search_box(
            d,
            p,
            Rect(x, y - 26., width - if coffee { 118. } else { 0. }, 20.),
            "Search options...",
        );
        if coffee {
            for (r, label, action) in [
                (
                    Rect(right - 116., y - 26., 94., 20.),
                    "Buy us a coffee!",
                    Action::Link("https://caffeinemc.net/donate"),
                ),
                (Rect(right - 20., y - 26., 20., 20.), "x", Action::CoffeeOff),
            ] {
                fill(d, r, if r.contains(p) { HOVER } else { TAB });
                shadow(d, label, r, WHITE);
                self.add(r, action);
            }
        }
        let special = self.group >= RAIL
            && (self.from_mods || (self.query.is_empty() && !self.on("m.show_all")));
        if special {
            self.scroll[0] = Scroll::default();
            let header = Rect(x, y, width, 20.);
            fill(d, header, HEADER);
            self.icon(d, self.group, x + 5., y + 4., 12., ACCENT);
            d.text(
                GROUPS[self.group].name,
                [x + 22., y + 6.],
                GROUPS[self.group].light,
                false,
            );
            let group = &GROUPS[self.group];
            let mut offset = 24.;
            // The standalone configuration screen omits the usual video sidebar.
            if matches!(group.switch, "m.sound_physics" | "m.presence_footsteps") {
                let count = group.tabs.len() as f32;
                let tab_width = (width - 4. * (count - 1.)) / count;
                for (index, &(label, _)) in group.tabs.iter().enumerate() {
                    let rect = Rect(x + index as f32 * (tab_width + 4.), y + offset, tab_width, 20.);
                    self.button(d, p, rect, label, Action::Tab(self.group, index), true);
                    if index == self.tab {
                        fill(d, Rect(rect.0, rect.1 + 19., rect.2, 1.), group.accent);
                    }
                }
                offset += 24.;
            }
            self.rows(d, p, Rect(x, y + offset, width, (height - offset).max(1.)));
        } else {
            let rail = self.sidebar(d, p, Rect(x, y, width, height));
            self.rows(d, p, Rect(x + rail, y, width - rail, height));
        }
        self.button(
            d,
            p,
            Rect(right - 65., fy, 65., 20.),
            "Done",
            Action::Done,
            !dirty,
        );
        self.button(
            d,
            p,
            Rect(right - 134., fy, 65., 20.),
            "Apply",
            Action::Apply,
            dirty,
        );
        if dirty {
            self.button(
                d,
                p,
                Rect(right - 203., fy, 65., 20.),
                "Undo",
                Action::Undo,
                true,
            );
        }
        if special && !self.from_mods {
            self.button(d, p, Rect(x, fy, 65., 20.), "Back", Action::Back, true);
        } else if !special {
            self.button(
                d,
                p,
                Rect(x, fy, 65., 20.),
                "Horizon",
                Action::Go("horizon"),
                !dirty,
            );
        }
        if self.error.is_empty()
            && width >= 343.
            && GROUPS[self.group].tabs[self.tab]
                .1
                .iter()
                .any(|r| r.key.starts_with("m."))
        {
            self.button(
                d,
                p,
                Rect(x + 69., fy, 65., 20.),
                "Defaults",
                Action::Defaults,
                true,
            );
        }
        if !self.error.is_empty() {
            d.text(&self.error, [x + 70., fy + 6.], 0xffff7474, false);
        }
    }
    fn sidebar(&mut self, d: &mut dyn DrawContext, p: Point, outer: Rect) -> f32 {
        let Rect(x, y, w, h) = outer;
        let mut entries = Vec::with_capacity(24);
        let mut height = 0.;
        let icon_room = if self.on("m.icons") { 18. } else { 0. };
        let mut longest = GROUPS[..RAIL]
            .iter()
            .map(|g| d.text_width(g.name) + icon_room)
            .fold(0f32, f32::max);
        let results = (!self.query.is_empty()).then(|| self.results());
        for (g, info) in GROUPS.iter().enumerate() {
            if (g >= RAIL && results.is_none() && !self.on("m.show_all")) || !self.visible_group(g)
            {
                continue;
            }
            if let Some(found) = &results
                && !found.iter().any(|&(i, _)| i == g)
            {
                continue;
            }
            if height > 0. {
                height += 4.;
            }
            longest = longest.max(d.text_width(info.name));
            entries.push((height, g, None, info.name));
            height += 18.;
            if info.tabs.len() == 1 {
                continue;
            }
            if self.on("m.collapse") && self.collapsed & (1 << g) != 0 && results.is_none() {
                continue;
            }
            for (t, &(name, _)) in info.tabs.iter().enumerate() {
                if results.as_ref().is_some_and(|r| !r.contains(&(g, t))) {
                    continue;
                }
                longest = longest.max(d.text_width(name));
                entries.push((height, g, Some(t), name));
                height += 18.;
            }
        }
        let scroll = height > h;
        // Keep the full list aligned with the Java layout, even with fewer mods.
        let minimum = if results.is_none() && self.on("m.reeses") {
            self.get("m.rail_width").parse::<f32>().unwrap_or(170.)
        } else {
            120.
        };
        let rail = (longest + if scroll { 32. } else { 24. })
            .max(minimum)
            .min((w * 0.35).floor().clamp(120., 220.));
        let width = rail - if scroll { 12. } else { 4. };
        let view = Rect(x, y, rail, h);
        self.scroll[0].layout(view, height);
        let top = y - self.scroll[0].offset();
        let icons = self.on("m.icons");
        let themed = self.on("m.colors");
        if d.push_clip(view.data()).is_err() {
            return rail;
        }
        for (dy, g, t, name) in entries {
            let info = &GROUPS[g];
            let area = Rect(x, top + dy, width, 18.);
            let visible = area.intersect(view);
            if visible.3 <= 0. {
                continue;
            }
            let active = self.group == g && t.map_or(info.tabs.len() == 1, |t| t == self.tab);
            let hover = visible.contains(p);
            let head = t.is_none();
            let fg = if !themed {
                if head || active || hover { WHITE } else { GREY }
            } else if active || head {
                info.light
            } else if hover {
                info.accent
            } else {
                info.dark
            };
            fill(
                d,
                area,
                if hover {
                    HOVER
                } else if head {
                    HEADER
                } else {
                    TAB
                },
            );
            if active {
                fill(
                    d,
                    Rect(x, area.1, 2., 18.),
                    if themed { info.accent } else { WHITE },
                );
            }
            let dx = if head && icons {
                self.icon(d, g, x + 4., area.1 + 4., 10., fg);
                18.
            } else if head {
                5.
            } else {
                10.
            };
            let room = width - dx - 2.;
            let over = (d.text_width(name) - room).max(0.);
            if over > 0. {
                if d.push_clip([x + dx, visible.1, room, visible.3]).is_ok() {
                    let seconds = self.start.unwrap().elapsed().as_secs_f32();
                    let phase = seconds * std::f32::consts::TAU / (over * 0.04).max(3.);
                    let shift = if self.on("m.reduced") {
                        0.
                    } else {
                        (over * (0.5 - 0.5 * (1.5707964 * phase.cos()).sin())).floor()
                    };
                    d.text(name, [x + dx - shift, area.1 + 5.], fg, !head);
                    let _ = d.pop_clip();
                }
            } else {
                d.text(name, [x + dx, area.1 + 5.], fg, !head);
            }
            self.add(visible, t.map_or(Action::Header(g), |t| Action::Tab(g, t)));
        }
        let _ = d.pop_clip();
        self.scrollbar(d, 0);
        rail
    }
    fn display(&self, row: Row) -> String {
        let raw = self.get(row.key);
        match row.kind {
            Kind::Choice(items) => items
                .iter()
                .find(|(k, _)| *k == raw)
                .map(|&(_, s)| s)
                .unwrap_or(raw)
                .to_owned(),
            Kind::Range(_, _, _, unit) => {
                let n = self.number(row);
                match (row.key, n) {
                    ("m.skin_base" | "m.skin_width" | "m.skin_head" | "m.skin_hand", _) => format!("{}.{:03}",n / 1000,n % 1000),
                    ("m.bar_max_time", 0) => "Unlimited".into(),
                    (k, 0) if k.starts_with("m.bbe_") => "Unlimited".into(),
                    ("v.guiScale" | "g.workers", 0) => "Auto".into(),
                    ("g.uploadBudgetKiB" | "g.chunkUpdates", 0) | ("v.maxFps", 260) => {
                        "Unlimited".into()
                    }
                    ("g.lodDistance" | "v.biomeBlendRadius", 0) => "Off".into(),
                    ("v.biomeBlendRadius", _) => format!("{}x{}", n * 2 + 1, n * 2 + 1),
                    ("g.uploadBudgetKiB", _) if n % 1024 == 0 => format!("{} MiB", n / 1024),
                    ("m.bobby_delete_after_days", 0) => "Never".into(),
                    ("m.etf_blink_time" | "m.etf_blink_rate", 0) => "Pack Default".into(),
                    (key, 1) if key.starts_with("m.") && matches!(unit, " spaces" | " blocks" | " days" | " ticks") => {
                        format!("1{}", unit.trim_end_matches('s'))
                    }
                    _ => format!("{n}{unit}"),
                }
            }
            Kind::Link(_) => ">".into(),
            Kind::Check => String::new(),
        }
    }
    fn rows(&mut self, d: &mut dyn DrawContext, p: Point, view: Rect) {
        let info = &GROUPS[self.group];
        let rows = info.tabs[self.tab].1;
        let mut y = 0.;
        let mut visible = Vec::new();
        for &row in rows {
            if !self.matches(self.group, self.tab, row) {
                continue;
            }
            if y > 0. && row.gap {
                y += 4.;
            }
            visible.push((row, y));
            y += 18.;
        }
        self.scroll[1].layout(view, y);
        let top = view.1 - self.scroll[1].offset();
        let width = view.2 - if y > view.3 { 12. } else { 0. };
        let accent = if self.on("m.colors") {
            info.accent
        } else {
            ACCENT
        };
        let mut tip = None;
        if d.push_clip(view.data()).is_err() {
            return;
        }
        if visible.is_empty() {
            caption(d, "No results", Rect(view.0, view.1, width, 22.), GREY);
        }
        for (row, offset) in visible {
            let area = Rect(view.0, top + offset, width, 18.);
            let part = area.intersect(view);
            if part.3 <= 0. {
                continue;
            }
            let hover = part.contains(p);
            let enabled = self.available(row)
                && (self.edits.is_empty() || !matches!(row.kind, Kind::Link(_)));
            let fg = if enabled { WHITE } else { GREY };
            fill(d, area, if hover { HOVER } else { NORMAL });
            if self.edits.contains_key(row.key) {
                fill(d, Rect(area.0, area.1, 2., 18.), accent);
            }
            let right = area.right() - 6.;
            let ry = area.1 + 5.;
            let mut room = width - 17.;
            if !enabled && row.key != "g.greedyMeshing" && !matches!(row.kind, Kind::Link(_)) {
                d.text("-", [right - 8., ry], GREY, false);
                room -= 12.;
            } else if matches!(row.kind, Kind::Check) {
                let c = if !enabled { GREY } else { accent };
                border(d, Rect(right - 10., area.1 + 4., 10., 10.), c);
                if self.on(row.key) {
                    fill(d, Rect(right - 8., area.1 + 6., 6., 6.), c);
                }
                room -= 14.;
            } else {
                let label = self.display(row);
                let mut end = right;
                if let Kind::Range(min, max, _, _) = row.kind
                    && (hover || matches!(self.drag,Some(Drag::Slider(r,_)) if r.key==row.key))
                    && width > 244.
                {
                    let x = right - 90.;
                    let pos = ((self.number(row) - min) as f32 / (max - min) as f32).clamp(0., 1.);
                    fill(d, Rect(x, area.1 + 8., 90., 1.), info.light);
                    fill(
                        d,
                        Rect(x + (pos * 90.).floor() - 2., area.1 + 4., 4., 10.),
                        WHITE,
                    );
                    end = x - 7.;
                }
                let len = d.text_width(&label);
                d.text(&label, [end - len, ry], fg, false);
                room -= len + right - end + 4.;
            }
            let title = crop(d, row.name, room.max(0.));
            d.text(&title, [area.0 + 6., ry], fg, false);
            if enabled {
                self.add(part, Action::Control(row));
            }
            if hover && self.drag.is_none() && self.on("m.tips") {
                let text = row.explanation();
                if !text.is_empty() || title != row.name {
                    tip = Some((row, text));
                }
            }
        }
        let _ = d.pop_clip();
        self.scrollbar(d, 1);
        if let Some((row, text)) = tip {
            if self.hovered.map(|h| h.0) != Some(row.key) {
                self.hovered = Some((row.key, Instant::now()));
            }
            if self.hovered.unwrap().1.elapsed().as_millis()
                >= self.get("m.tip_delay").parse().unwrap_or(500)
            {
                let [w, h] = d.size();
                let lines = line_wrap(d, text, 168.);
                let tw = (d.text_width(row.name) + 12.).max(180.).min(w - 6.);
                let th = 20. + lines.len() as f32 * 10.;
                let x = (p[0] + 12.).min(w - tw - 4.).max(3.);
                let y = if p[1] + th + 10. >= h {
                    (p[1] - th - 8.).max(3.)
                } else {
                    p[1] + 10.
                };
                fill(d, Rect(x, y, tw, th), 0xf0000000);
                fill(d, Rect(x, y, 2., th), accent);
                d.text(row.name, [x + 6., y + 6.], info.light, false);
                for (i, line) in lines.iter().enumerate() {
                    d.text(line, [x + 6., y + 17. + 10. * i as f32], WHITE, false);
                }
            }
        } else {
            self.hovered = None;
        }
    }
}
include!("screens.rs");
include!("mods.rs");
include!("debug_menu.rs");
include!("curve_editor.rs");
include!("lod.rs");
include!("iris.rs");
#[path = "world_menu.rs"]
pub mod worlds;
#[cfg(test)]
mod tests {
    #[test]
    fn reset_requires_a_deliberate_choice() {
        let mut menu = super::Menu::default();
        menu.on_page("reset_keys");
        menu.reset_key("enter");
        assert!(menu.pending.go.is_none());
        menu.reset_key("tab");
        menu.reset_key("space");
        assert_eq!(menu.pending.go.take(), Some("cancel_reset"));
        menu.reset_key("left");
        menu.reset_key("escape");
        menu.reset_key("enter");
        assert_eq!(menu.pending.go.take(), Some("cancel_reset"));
        menu.reset_key("left");
        menu.reset_key("enter");
        assert_eq!(menu.pending.go, Some("reset_all"));
    }
    use super::*;
    #[test]
    fn independent_mod_switches_preserve_native_choices_and_have_registered_defaults() {
        let mut names = std::collections::HashSet::new();
        let mut s = Menu::default();
        s.receive(
            "",
            "lodDistance:8192",
            "dynamicLights:true\nthreeDSkinLayers:true\nbetterGrass:fast",
            vec![],
        );
        for group in GROUPS {
            assert!(names.insert(group.switch), "{}", group.name);
            if let Some(key) = group.switch.strip_prefix("m.") {
                assert_eq!(
                    crate::preference_default(key).as_deref(),
                    Some(if matches!(key, "voice_chat" | "bobby" | "capes") { "false" } else { "true" }),
                    "{}",
                    group.name
                );
                s.values.insert(group.switch.into(), "true".into());
            }
            for row in group.tabs.iter().flat_map(|t| t.1) {
                if let Some(key) = row.key.strip_prefix("m.") {
                    let def = crate::preference_default(key)
                        .unwrap_or_else(|| panic!("unregistered {key}"));
                    match row.kind {
                        Kind::Check => assert!(def.parse::<bool>().is_ok(), "{key}"),
                        Kind::Range(lo, hi, step, _) => {
                            let n = def.parse::<i32>().unwrap();
                            assert!((lo..=hi).contains(&n) && (n - lo) % step == 0, "{key}");
                        }
                        Kind::Choice(items) => assert!(items.iter().any(|v| v.0 == def), "{key}"),
                        _ => panic!("{key}"),
                    }
                }
            }
        }
        for (i, group) in GROUPS.iter().enumerate() {
            assert!(s.on(group.switch), "{}", group.name);
            s.toggle_group(i);
            for other in GROUPS {
                assert_eq!(
                    s.on(other.switch),
                    other.switch != group.switch,
                    "{} -> {}",
                    group.name,
                    other.name
                );
            }
            s.toggle_group(i);
            assert!(s.edits.is_empty(), "{}: {:?}", group.name, s.edits);
        }
    }
    #[test]
    fn preference_controls_agree_with_registration_and_round_trip() {
        let mut menu = Menu::default();
        let mut unique = std::collections::HashSet::new();
        for &(name, _) in crate::PREFS.iter().chain(crate::features::KEYS) {
            assert!(unique.insert(name), "duplicate toggle: {name}");
        }
        for &(name, low, high, step, init) in crate::features::RANGES {
            assert!(unique.insert(name), "duplicate setting: {name}");
            assert!(step > 0 && (low..=high).contains(&init), "{name}");
        }
        for row in GROUPS.iter().flat_map(|g| g.tabs).flat_map(|tab| tab.1).copied() {
            let Some(key) = row.key.strip_prefix("m.") else { continue };
            let default = crate::preference_default(key).unwrap();
            menu.values.insert(row.key.into(), default.clone());
            let range = crate::features::RANGES.iter().find(|r| r.0 == key);
            match row.kind {
                Kind::Check => {
                    assert!(range.is_none(), "{key}");
                    menu.change(row, false);
                    assert_ne!(menu.get(row.key), default, "{key}");
                    menu.change(row, false);
                }
                Kind::Range(lo, hi, step, _) => {
                    let &(_, min, max, tick, _) = range.unwrap();
                    assert_eq!((lo, hi, step), (min, max, tick), "{key}");
                    for value in [lo, hi, default.parse().unwrap()] {
                        menu.set_number(row, value);
                        assert_eq!(menu.number(row), value, "{key}");
                    }
                }
                Kind::Choice(values) => {
                    let &(_, low, high, step, _) = range.unwrap();
                    let mut seen = std::collections::HashSet::new();
                    for _ in values {
                        menu.change(row, false);
                        let value: i32 = menu.get(row.key).parse().unwrap();
                        assert!(seen.insert(value) && (low..=high).contains(&value), "{key}");
                        assert_eq!((value - low) % step, 0, "{key}");
                    }
                }
                Kind::Link(_) => unreachable!(),
            }
            assert_eq!(menu.get(row.key), default, "{key}");
            assert!(!menu.edits.contains_key(row.key), "{key}");
        }
    }
    #[test]
    fn grass_fast_and_fancy_have_distinct_reversible_states() {
        let mut m=Menu::default();
        m.receive("","","betterGrass:fancy",vec![]);
        m.values.insert("m.grass_simple".into(),"false".into());
        m.values.insert("m.grass_memory".into(),"0".into());
        m.put("x.betterGrass","simple".into());
        assert_eq!(m.get("x.betterGrass"),"simple");
        assert_eq!(m.get("m.grass_simple"),"true");
        let grass=GROUPS.iter().position(|g|g.switch=="grass").unwrap();
        m.toggle_group(grass);
        assert_eq!(m.get("x.betterGrass"),"off");
        m.toggle_group(grass);
        assert_eq!(m.get("x.betterGrass"),"simple");
        m.put("x.betterGrass","fancy".into());
        assert_eq!(m.get("m.grass_simple"),"false");
        assert!(m.edits.is_empty());
    }
    #[test]
    fn graphs_are_exclusive_and_defaults_only_stage_this_pages_mod_choices() {
        let mut s = Menu::default();
        s.group = crate::catalog::DEBUG;
        let rows = GROUPS[s.group].tabs[0].1;
        for r in rows {
            if let Some(key) = r.key.strip_prefix("m.") {
                s.values
                    .insert(r.key.into(), crate::preference_default(key).unwrap());
            }
        }
        for key in ["m.debug_tps", "m.debug_ping"] {
            s.change(*rows.iter().find(|r| r.key == key).unwrap(), false);
        }
        assert!(!s.on("m.debug_tps") && s.on("m.debug_ping"));
        s.put("g.lodDistance", "256".into());
        s.put("m.head_hat", "false".into());
        s.restore_page();
        assert!(!s.on("m.debug_ping"));
        assert_eq!(s.edits.len(), 2);
        assert_eq!(s.get("g.lodDistance"), "256");
    }
    #[test]
    fn edits_reuse_live_values_and_lod_recovers_its_previous_radius() {
        let mut s = Menu::default();
        s.receive(
            "enableVsync:true",
            "lodDistance:384",
            "threeDSkinLayers:false",
            vec![],
        );
        let lod = GROUPS[crate::catalog::DH].tabs[0].1[0];
        s.change(lod, false);
        assert_eq!(s.get("g.lodDistance"), "0");
        s.change(lod, false);
        assert_eq!(s.get("g.lodDistance"), "384");
        assert!(s.edits.is_empty());
        s.change(GROUPS[crate::catalog::SKIN].tabs[0].1[0], false);
        assert!(s.on("x.threeDSkinLayers"));
        assert_eq!(s.values["x.threeDSkinLayers"], "false");
    }
    #[test]
    fn clouds_use_live_names_and_a_missing_gpu_override_is_automatic() {
        let mut s = Menu::default();
        s.receive("renderClouds:\"true\"", "", "", vec![]);
        let clouds = GROUPS[0].tabs[1]
            .1
            .iter()
            .find(|r| r.key == "v.renderClouds")
            .unwrap();
        s.change(*clouds, false);
        assert_eq!(s.get(clouds.key), "false");
        s.change(*clouds, true);
        assert!(s.edits.is_empty());
        assert_eq!(s.get("g.forceGpuCulling"), "auto");
        s.receive("", "forceGpuCulling:false", "", vec![]);
        assert_eq!(s.get("g.forceGpuCulling"), "false");
    }
    #[test]
    fn partial_scroll_accumulates_and_clamps() {
        let mut s = Menu::default();
        s.on_page("video");
        s.scroll[0].layout(Rect(0., 0., 120., 100.), 180.);
        for _ in 0..4 {
            s.wheel([50., 30.], -0.25, false);
        }
        assert_eq!(s.scroll[0].pos, 6.);
        s.wheel([50., 30.], -100., false);
        assert_eq!(s.scroll[0].pos, 80.);
        s.wheel([50., 30.], 100., false);
        assert_eq!(s.scroll[0].pos, 0.);
    }
    #[test]
    fn special_values_and_unit_labels_match_the_effective_setting() {
        let mut menu = Menu::default();
        for (key, n, expected) in [
            ("m.bobby_delete_after_days", 0, "Never"),
            ("m.bobby_delete_after_days", 1, "1 day"),
            ("m.bobby_delete_after_days", 2, "2 days"),
            ("m.head_gap", 1, "1 space"),
            ("m.etf_blink_time", 0, "Pack Default"),
            ("m.etf_blink_rate", 0, "Pack Default"),
            ("m.etf_blink_time", 1, "1 tick"),
            ("m.minimum_free_space_below", 1, "1 block"),
        ] {
            let row = GROUPS.iter().flat_map(|g| g.tabs.iter().flat_map(|(_, rows)| *rows))
                .find(|row| row.key == key).unwrap();
            menu.values.insert(key.into(), n.to_string());
            assert_eq!(menu.display(*row), expected, "{key}");
        }
    }
    #[test]
    fn every_control_has_a_destination() {
        for group in GROUPS {
            let [author, _, website, _, _, _] = crate::metadata::details(group.sprite);
            assert!(!author.is_empty() && !website.is_empty(), "missing credits for {}", group.name);
            assert!(!group.tabs.is_empty());
            for (_, rows) in group.tabs {
                assert!(!rows.is_empty());
                for r in *rows {
                    assert!(
                        r.key.contains('.') || r.key == "lod" || matches!(r.kind, Kind::Link(_))
                    );
                }
            }
        }
        let mut s = Menu::default();
        s.on_page("video");
        s.query = "leaves culling".into();
        s.filter();
        assert_eq!(GROUPS[s.group].tabs[s.tab].0, "Leaves Culling");
    }
}
