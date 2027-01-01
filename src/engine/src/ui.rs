//! Simple Voice Chat 2.6.28 geometry in scaled GUI pixels. Layout and hit tests
//! share the same rectangles. The platform paints these commands with its atlas.
use crate::{Settings, net::Mode};

type Rect = [f32; 4];
type Point = [f32; 2];
#[derive(Debug, Clone, PartialEq)]
pub enum Draw {
    Fill(Rect, u32),
    Text(String, Point, u32, bool),
    Texture(&'static str, Rect, Rect),
    Scaled(String, Point, f32),
    Widget(&'static str, Rect),
    Face(u128, Rect),
    Clip(Rect),
    EndClip,
    Tip(String, Point),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Page {
    #[default]
    Home,
    Settings,
    Volumes,
    Groups,
    Members,
    Create,
    Password,
    Mic,
    Speaker,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Field {
    Name,
    Password,
    JoinPassword,
    Search,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Slider {
    Volume,
    Gain,
    Threshold,
    Player(u128),
    Scroll,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Page(Page),
    Mute,
    Disable,
    Hide,
    GroupHud,
    Mode,
    Rebind,
    Audio,
    Test,
    SpeakerTest,
    Device(usize),
    Slide(Slider),
    Set(Slider, i32),
    Join(u128),
    JoinWithPassword,
    Leave,
    Focus(Field),
    Kind,
    Create,
    Close,
}
#[derive(Clone, Debug)]
pub struct GroupRow {
    pub id: u128,
    pub name: String,
    pub has_password: bool,
    pub members: Vec<String>,
    pub ours: bool,
    pub kind: i16,
}
#[derive(Clone, Debug)]
pub struct Player {
    pub id: u128,
    pub name: String,
    pub group: Option<u128>,
    pub disabled: bool,
    pub talking: bool,
    pub percent: i32,
    pub own: bool,
}
pub struct View {
    pub settings: Settings,
    pub level_db: f32,
    pub connected: bool,
    pub groups_enabled: bool,
    pub groups: Vec<GroupRow>,
    pub players: Vec<Player>,
    pub other: i32,
    pub ptt: String,
    pub group_hud: bool,
    pub audio: u8,
    pub devices: Vec<String>,
    pub selected: String,
    pub testing: bool,
    pub test_error: Option<String>,
}
#[derive(Clone, Copy, Debug)]
struct Widget {
    rect: Rect,
    action: Action,
}
#[derive(Default)]
pub struct Menu {
    pub open: bool,
    pub page: Page,
    close_requested: bool,
    pub name: String,
    pub password: String,
    pub kind: i16,
    pub focus: Option<Field>,
    pub joining: Option<u128>,
    pub join_password: String,
    search: String,
    caret: usize,
    select: bool,
    pub listening: bool,
    pub rebind: Option<String>,
    pub message: Option<(String, u32)>,
    scroll: f32,
    limit: f32,
    skip_char: Option<char>,
    widgets: Vec<Widget>,
    drag: Option<Widget>,
    keyboard: Option<Action>,
    pub devices: Vec<String>,
    pub outside: bool,
    pub previous: Option<u128>,
    pub click: bool,
    pub meter: f32,
}
const INK: u32 = 0x404040;
const WHITE: u32 = 0xffffff;
const GREY: u32 = 0xa0a0a0;
const RED: u32 = 0xff5555;
const TYPES: [&str; 3] = ["Normal", "Open", "Isolated"];
const TYPES_HELP: [&str; 3] = [
    "Players who are not in your group can't hear you, but you can hear them.",
    "Players who are not in your group can hear you, and you can hear them too.",
    "Players who are not in your group can't hear you, and you can't hear them either.",
];
fn inside([x, y, w, h]: Rect, [a, b]: Point) -> bool {
    a >= x && b >= y && a < x + w && b < y + h
}
fn gain_db(gain: u32) -> f32 {
    20. * (gain as f32 / 100.).log10()
}
impl Slider {
    fn range(self) -> (f32, f32) {
        match self {
            Self::Volume => (0., 300.),
            Self::Gain => (-40., 24.),
            Self::Threshold => (-127., 0.),
            Self::Player(_) => (0., 400.),
            Self::Scroll => (0., 1.),
        }
    }
    fn position(self, n: i32) -> f32 {
        let (l, h) = self.range();
        let v = if self == Self::Gain { gain_db(n.max(1) as u32) } else { n as f32 };
        ((v - l) / (h - l)).clamp(0., 1.)
    }
    fn value(self, t: f32) -> i32 {
        let (l, h) = self.range();
        let v = l + t.clamp(0., 1.) * (h - l);
        (if self == Self::Gain { 100. * 10f32.powf(v / 20.) } else { v }).round() as i32
    }
}
struct Paint<'a> {
    mouse: Point,
    width: &'a dyn Fn(&str) -> f32,
    draw: Vec<Draw>,
    widgets: Vec<Widget>,
    focus: Option<Action>,
    tip: Option<String>,
    clip: Option<Rect>,
}
impl Paint<'_> {
    fn hit(&self, r: Rect) -> bool {
        inside(r, self.mouse) && self.clip.is_none_or(|c| inside(c, self.mouse))
    }
    fn text(&mut self, x: f32, y: f32, s: &str, c: u32, shadow: bool) {
        self.draw.push(Draw::Text(s.into(), [x, y], c, shadow))
    }
    fn center(&mut self, x: f32, y: f32, s: &str, c: u32, shadow: bool) {
        self.text((x - ((self.width)(s) / 2.).floor()).floor(), y, s, c, shadow)
    }
    fn fit(&self, s: &str, w: f32) -> String {
        if (self.width)(s) <= w {
            return s.into();
        }
        let mut t = String::new();
        for c in s.chars() {
            t.push(c);
            if (self.width)(&t) + (self.width)("...") > w {
                t.pop();
                break;
            }
        }
        t + "..."
    }
    fn tex(&mut self, k: &'static str, x: f32, y: f32, w: f32, h: f32, u: f32, v: f32) {
        self.draw.push(Draw::Texture(k, [u, v, w, h], [x, y, w, h]))
    }
    fn icon(&mut self, k: &'static str, x: f32, y: f32, on: bool) {
        self.tex(k, x, y, 16., 16., if on { 16. } else { 0. }, 0.)
    }
    fn area(&mut self, mut r: Rect, a: Action, active: bool, tip: &str) -> bool {
        if self.hit(r) && !tip.is_empty() {
            self.tip = Some(tip.into())
        }
        if !active {
            return false;
        }
        if let Some([_, top, _, height]) = self.clip {
            let end = (r[1] + r[3]).min(top + height);
            r[1] = r[1].max(top);
            r[3] = end - r[1];
            if r[3] <= 0. {
                return false;
            }
        }
        self.widgets.push(Widget { rect: r, action: a });
        self.hit(r) || self.focus == Some(a)
    }
    fn button(&mut self, x: f32, y: f32, w: f32, s: &str, a: Action, active: bool, tip: &str) {
        let r = [x, y, w, 20.];
        let hover = self.area(r, a, active, tip);
        self.draw.push(Draw::Widget(
            if !active {
                "button_disabled"
            } else if hover {
                "button_highlighted"
            } else {
                "button"
            },
            r,
        ));
        if !s.is_empty() {
            let label = self.fit(s, w - 4.);
            self.center(x + (w / 2.).floor(), y + 6., &label, if active { WHITE } else { GREY }, true)
        }
    }
    fn image(&mut self, x: f32, y: f32, k: &'static str, on: bool, a: Action, active: bool, tip: &str) {
        self.button(x, y, 20., "", a, active, tip);
        self.icon(k, x + 2., y + 2., on)
    }
    fn slider(&mut self, x: f32, y: f32, w: f32, k: Slider, n: i32, label: &str, active: bool, meter: f32) {
        let r = [x, y, w, 20.];
        let warning = (k == Slider::Threshold && n >= -10) || (k == Slider::Gain && gain_db(n as u32).round() > 10.);
        let help = match k {
            Slider::Threshold if n == 0 && active => "0 dB deactivates the microphone!",
            Slider::Gain if warning => "Exceeding 10 dB amplification may produce audio distortion and other issues!",
            _ => "",
        };
        let hover = self.area(r, Action::Slide(k), active, help);
        self.draw.push(Draw::Widget("slider", r));
        if meter > 0. {
            let mw = ((w - 2.) * meter.clamp(0., 1.)).floor();
            if mw >= 1. {
                self.tex("voice_activation_slider", x + 1., y + 1., mw, 18., 0., 0.)
            }
        }
        if !active {
            return;
        }
        self.draw.push(Draw::Widget(
            if hover { "slider_handle_highlighted" } else { "slider_handle" },
            [x + (k.position(n) * (w - 8.)).floor(), y, 8., 20.],
        ));
        if (self.width)(label) > w - 4. {
            let scale = (w - 4.) / (self.width)(label);
            self.draw.push(Draw::Scaled(label.into(), [x + 2., y + 10. - 4. * scale], scale));
        } else {
            self.center(x + (w / 2.).floor(), y + 6., label, if warning { RED } else { WHITE }, true)
        }
    }
    fn mute(&mut self, v: &View, x: f32, y: f32) {
        // A mute inherited from the engine's J hotkey must remain reversible in PTT mode.
        let enabled = v.settings.mode == Mode::Voice || v.settings.muted;
        self.image(
            x,
            y,
            "microphone_button",
            v.settings.muted,
            Action::Mute,
            enabled,
            if !enabled {
                "You can't mute your microphone when using push to talk."
            } else if v.settings.muted {
                "Press to unmute your microphone."
            } else {
                "Press to mute your microphone."
            },
        )
    }
    fn disable(&mut self, v: &View, x: f32, y: f32) {
        self.image(
            x,
            y,
            "speaker_button",
            v.settings.disabled,
            Action::Disable,
            true,
            if v.settings.disabled { "Press to enable all voice chat sounds." } else { "Press to disable all voice chat sounds." },
        )
    }
    fn outline(&mut self, r: Rect, color: u32) {
        let [x, y, w, h] = r;
        for b in [[x, y, w, 1.], [x, y + h - 1., w, 1.], [x, y, 1., h], [x + w - 1., y, 1., h]] {
            self.draw.push(Draw::Fill(b, color))
        }
    }
}

impl Menu {
    pub fn open(&mut self, by: Option<char>) {
        *self = Self { open: true, skip_char: by, ..Self::default() }
    }
    pub fn reset(&mut self) {
        *self = Self::default()
    }
    pub fn close(&mut self) {
        self.reset();
        self.close_requested = true
    }
    pub fn take_close(&mut self) -> bool {
        std::mem::take(&mut self.close_requested)
    }
    pub fn sync_open(&mut self, ours: bool) {
        if !ours && self.open {
            self.reset()
        }
    }
    pub fn hit_rect(&self, a: &Action) -> Option<Rect> {
        self.widgets.iter().find(|w| w.action == *a).map(|w| w.rect)
    }
    pub fn say(&mut self, t: impl Into<String>, bad: bool) {
        self.message = Some((t.into(), if bad { RED } else { WHITE }))
    }
    pub fn go(&mut self, page: Page) {
        self.page = page;
        self.widget_reset();
        self.message = None;
        self.focus = match page {
            Page::Create => Some(Field::Name),
            Page::Password => Some(Field::JoinPassword),
            _ => None,
        };
        self.caret = self.field().chars().count();
        self.scroll = 0.;
        self.limit = 0.;
        self.listening = false;
        self.select = false;
        self.skip_char = None;
        if page != Page::Password {
            self.joining = None;
            self.join_password.clear()
        }
        if page != Page::Create {
            self.password.clear();
            self.name.clear();
            self.kind = 0
        }
        if page != Page::Volumes {
            self.search.clear()
        }
    }
    fn widget_reset(&mut self) {
        self.widgets.clear();
        self.keyboard = None;
        self.drag = None
    }
    fn field(&self) -> &str {
        match self.focus {
            Some(Field::Name) => &self.name,
            Some(Field::Password) => &self.password,
            Some(Field::JoinPassword) => &self.join_password,
            Some(Field::Search) => &self.search,
            None => "",
        }
    }
    fn update(&mut self, s: String) {
        match self.focus {
            Some(Field::Name) => self.name = s,
            Some(Field::Password) => self.password = s,
            Some(Field::JoinPassword) => self.join_password = s,
            Some(Field::Search) => {
                self.search = s;
                self.scroll = 0.
            }
            None => {}
        }
    }
    pub fn char_typed(&mut self, c: char) {
        if self.skip_char.take() == Some(c.to_ascii_lowercase()) || self.focus.is_none() || c.is_control() || c == '§' {
            return;
        }
        let mut t: Vec<char> = if self.select { vec![] } else { self.field().chars().collect() };
        let max = match self.focus {
            Some(Field::Search) => 16,
            Some(Field::JoinPassword) => 32,
            _ => 24,
        };
        if t.len() >= max || (self.focus != Some(Field::Search) && self.caret == 0 && c.is_whitespace()) {
            return;
        }
        if self.select {
            self.caret = 0;
            self.select = false
        }
        t.insert(self.caret.min(t.len()), c);
        self.caret += 1;
        self.update(t.into_iter().collect());
        self.message = None;
    }
    pub fn typing(&self) -> bool {
        self.focus.is_some() || self.listening
    }
    pub fn focused_slider(&self) -> Option<Slider> {
        if let Some(Action::Slide(k)) = self.keyboard { Some(k) } else { None }
    }
    pub fn select_all(&mut self) {
        self.select = true;
        self.caret = 0
    }
    pub fn scroll_by(&mut self, steps: i32) {
        self.scroll = (self.scroll - steps as f32 * 18.).clamp(0., self.limit)
    }
    pub fn key(&mut self, key: &str, shift: bool) -> Option<Action> {
        use Action as A;
        let k = key.strip_prefix("key.keyboard.").unwrap_or(key);
        if self.listening {
            self.listening = false;
            self.rebind = Some(if k == "escape" { "key.keyboard.unknown".into() } else { key.into() });
            return None;
        }
        if k == "escape" {
            return Some(if matches!(self.page, Page::Mic | Page::Speaker) { A::Page(Page::Settings) } else { A::Close });
        }
        if k == "tab" && !self.widgets.is_empty() {
            let idx = self
                .widgets
                .iter()
                .position(|w| self.keyboard == Some(w.action) || matches!(w.action,A::Focus(f) if Some(f)==self.focus));
            let len = self.widgets.len();
            let next = if shift { (idx.unwrap_or(0) + len - 1) % len } else { idx.map_or(0, |i| (i + 1) % len) };
            self.keyboard = Some(self.widgets[next].action);
            self.focus = None;
            if let Some(A::Focus(f)) = self.keyboard {
                return Some(A::Focus(f));
            }
            return None;
        }
        if k == "enter" || k == "keypad.enter" || (k == "space" && !self.typing()) {
            if let Some(a) = self.keyboard.filter(|a| !matches!(a, A::Focus(_) | A::Slide(_))) {
                return Some(a);
            }
            return match self.page {
                Page::Create if !self.name.is_empty() => Some(A::Create),
                Page::Password if !self.join_password.is_empty() => Some(A::JoinWithPassword),
                _ => None,
            };
        }
        if self.focus.is_some() {
            let mut t: Vec<char> = self.field().chars().collect();
            self.caret = self.caret.min(t.len());
            match k {
                "backspace" | "delete" if self.select => {
                    t.clear();
                    self.caret = 0
                }
                "backspace" if self.caret > 0 => {
                    self.caret -= 1;
                    t.remove(self.caret);
                }
                "delete" if self.caret < t.len() => {
                    t.remove(self.caret);
                }
                "left" => self.caret = self.caret.saturating_sub(1),
                "right" => self.caret = (self.caret + 1).min(t.len()),
                "home" => self.caret = 0,
                "end" => self.caret = t.len(),
                _ => return None,
            }
            self.select = false;
            self.update(t.into_iter().collect());
            self.message = None
        } else if k == "up" || k == "down" {
            self.scroll_by(if k == "up" { 1 } else { -1 })
        }
        None
    }
    pub fn act(&mut self, a: Action) -> Option<Action> {
        match a {
            Action::Close => self.close(),
            Action::Focus(f) => {
                self.focus = Some(f);
                self.select = false;
                self.caret = self.field().chars().count()
            }
            Action::Kind => self.kind = (self.kind + 1) % 3,
            Action::Rebind => self.listening = true,
            _ => return Some(a),
        }
        None
    }
    pub fn hit(&mut self, at: Point) -> Option<Action> {
        self.keyboard = None;
        self.select = false;
        self.focus = None;
        self.drag = None;
        let w = self.widgets.iter().rev().find(|w| inside(w.rect, at)).copied()?;
        match w.action {
            Action::Slide(_) => {
                self.drag = Some(w);
                self.drag_to(at)
            }
            a => {
                self.click = !matches!(a, Action::Focus(_));
                Some(a)
            }
        }
    }
    pub fn drag_to(&mut self, [mx, my]: Point) -> Option<Action> {
        let w = self.drag?;
        let Action::Slide(k) = w.action else { return None };
        let [x, y, width, h] = w.rect;
        if k == Slider::Scroll {
            let thumb = thumb_height(h, self.limit);
            self.scroll = ((my - y - thumb / 2.) / (h - thumb).max(1.)).clamp(0., 1.) * self.limit;
            return None;
        }
        Some(Action::Set(k, k.value((mx - x - 4.) / (width - 8.))))
    }
    pub fn release(&mut self) {
        self.click = self.drag.take().is_some_and(|w| !matches!(w.action, Action::Slide(Slider::Scroll)))
    }
    fn edit(&self, p: &mut Paint, r: Rect, f: Field, s: &str) {
        let [x, y, w, h] = r;
        let selected = self.focus == Some(f);
        p.area(r, Action::Focus(f), true, "");
        let search = f == Field::Search;
        if !search {
            p.draw.push(Draw::Fill(r, 0xff000000));
            p.outline(r, if selected { 0xffffffff } else { 0xffa0a0a0 })
        }
        let tx = x + if search { 0. } else { 4. };
        let ty = y + if search { 0. } else { 3. };
        if s.is_empty() && search && !selected {
            p.text(tx, ty, "Search...", 0xaaaaaa, true);
            return;
        }
        let mut shown = s.to_owned();
        let mut before = s.chars().take(if selected { self.caret } else { 0 }).collect::<String>();
        let avail = w - 8.;
        while !before.is_empty() && (p.width)(&before) > avail - 3. {
            before.remove(0);
            shown.remove(0);
        }
        p.draw.push(Draw::Clip([tx, y, avail, h]));
        if selected && self.select {
            p.draw.push(Draw::Fill([tx, ty - 1., (p.width)(s), 10.], 0xff0000cc))
        }
        p.text(tx, ty, &shown, if search { WHITE } else { 0xe0e0e0 }, true);
        if selected
            && !self.select
            && std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_millis() % 600 < 300
        {
            let cx = tx + (p.width)(&before);
            if self.caret < s.chars().count() {
                p.draw.push(Draw::Fill([cx - 1., ty - 1., 1., 10.], 0xffd0d0d0))
            } else {
                p.text(cx, ty, "_", WHITE, true)
            }
        }
        p.draw.push(Draw::EndClip)
    }
    pub fn draw(&mut self, v: &View, [w, h]: Point, mouse: Point, width: &dyn Fn(&str) -> f32) -> Vec<Draw> {
        let mut p = Paint { mouse, width, focus: self.keyboard, draw: vec![], widgets: vec![], tip: None, clip: None };
        if !self.open {
            return vec![];
        }
        self.skip_char = None;
        let group = v.groups.iter().find(|g| g.ours);
        if matches!(self.page, Page::Groups | Page::Members | Page::Create | Page::Password) {
            if !v.groups_enabled || !v.connected {
                self.go(Page::Home)
            } else if group.is_some() && self.previous != group.map(|g| g.id) {
                self.go(Page::Members)
            } else if self.page == Page::Members && group.is_none() {
                self.go(Page::Groups)
            }
        }
        self.previous = group.map(|g| g.id);
        let panel = |a: f32, b: f32| (((w - a) / 2.).trunc(), ((h - b) / 2.).trunc().max(0.));
        match self.page {
            Page::Home => {
                let (x, y) = panel(195., 76.);
                p.tex("gui_voicechat", x, y, 195., 76., 0., 0.);
                p.center(x + 97., y + 7., "Voice Chat", INK, false);
                p.button(x + 6., y + 21., 75., "Settings", Action::Page(Page::Settings), true, "");
                p.button(
                    x + 115.,
                    y + 21.,
                    75.,
                    "Group",
                    Action::Page(if group.is_some() { Page::Members } else { Page::Groups }),
                    v.connected && v.groups_enabled,
                    if !v.connected {
                        "Voice chat not connected"
                    } else if !v.groups_enabled {
                        "Groups are disabled on this server"
                    } else {
                        ""
                    },
                );
                p.mute(v, x + 6., y + 50.);
                p.disable(v, x + 28., y + 50.);
                p.image(x + 50., y + 50., "adjust_volumes", false, Action::Page(Page::Volumes), true, "Adjust Volumes");
                p.image(
                    x + 169.,
                    y + 50.,
                    "hide_button",
                    !v.settings.hud,
                    Action::Hide,
                    true,
                    if v.settings.hud { "Press to hide all voice chat icons." } else { "Press to show all voice chat icons." },
                );
            }
            Page::Settings => {
                let (x, y) = panel(248., 219.);
                self.settings(&mut p, x, y, v)
            }
            Page::Create => {
                let (x, y) = panel(195., 124.);
                p.tex("gui_create_group", x, y, 195., 124., 0., 0.);
                p.center(x + 97., y + 7., "Create Group", INK, false);
                p.text(x + 8., y + 21., "Group Name", INK, false);
                self.edit(&mut p, [x + 7., y + 30., 181., 14.], Field::Name, &self.name);
                p.text(x + 8., y + 47., "Password (Optional)", INK, false);
                self.edit(&mut p, [x + 7., y + 56., 181., 14.], Field::Password, &self.password);
                p.button(
                    x + 6.,
                    y + 74.,
                    183.,
                    &format!("Group Type: {}", TYPES[self.kind as usize]),
                    Action::Kind,
                    true,
                    TYPES_HELP[self.kind as usize],
                );
                p.button(x + 6., y + 97., 183., "Create Group", Action::Create, !self.name.is_empty(), "")
            }
            Page::Password => {
                let (x, y) = panel(195., 74.);
                p.tex("gui_enter_password", x, y, 195., 74., 0., 0.);
                p.center(x + 97., y + 7., "Enter Group Password", INK, false);
                p.text(x + 8., y + 21., "Password", INK, false);
                self.edit(&mut p, [x + 7., y + 30., 181., 14.], Field::JoinPassword, &self.join_password);
                p.button(x + 7., y + 47., 181., "Join Group", Action::JoinWithPassword, !self.join_password.is_empty(), "")
            }
            _ => self.list(&mut p, w, h, v, group),
        }
        if let Some((t, c)) = &self.message {
            p.center(w / 2., h - 15., t, *c, true)
        }
        if let Some(t) = p.tip {
            p.draw.push(Draw::Tip(t, mouse))
        }
        self.widgets = p.widgets;
        p.draw
    }

    fn settings(&mut self, p: &mut Paint, x: f32, y: f32, v: &View) {
        let s = &v.settings;
        let a = x + 10.;
        if !self.outside {
            p.tex("gui_voicechat_settings", x, y, 248., 219., 0., 0.)
        }
        p.center(x + 124., y + 7., "Voice Chat Settings", if self.outside { WHITE } else { INK }, self.outside);
        p.slider(a, y + 20., 228., Slider::Volume, s.volume as i32, &format!("Voice Chat Volume: {}%", s.volume), true, 0.);
        p.slider(
            a,
            y + 41.,
            227.,
            Slider::Gain,
            s.mic_gain as i32,
            &format!("Microphone Gain: {} dB", gain_db(s.mic_gain).round() as i32),
            true,
            0.,
        );
        p.button(
            a,
            y + 62.,
            228.,
            "Noise Suppression: OFF",
            Action::Mode,
            false,
            "Noise suppression is unavailable in this voice engine.",
        );
        p.image(
            a,
            y + 83.,
            "microphone_button",
            !v.testing,
            Action::Test,
            true,
            if v.testing { "Press to disable microphone testing." } else { "Press to enable microphone testing." },
        );
        let voice = s.mode == Mode::Voice;
        p.button(
            a + 21.,
            y + 83.,
            207.,
            if voice { "Activation Method: Voice" } else { "Activation Method: Push to Talk" },
            Action::Mode,
            true,
            "",
        );
        if voice {
            p.button(
                a,
                y + 104.,
                228.,
                "Voice Activation: Manual",
                Action::Mode,
                false,
                "Automatic detection is unavailable. Set the threshold below.",
            )
        } else {
            let key = if v.ptt == "not bound" { "Not Bound" } else { &v.ptt };
            if self.listening {
                p.button(a, y + 104., 228., "", Action::Rebind, true, "Press to assign a key.");
                let text = p.fit(key, 120.);
                let prefix = "Push to Talk: ";
                let mut left = (a + 114. - (p.width)(&format!("{prefix}> {text} <")) * 0.5).floor();
                let ty = y + 110.;
                p.text(left, ty, prefix, WHITE, true);
                left += (p.width)(prefix);
                p.text(left, ty, "> ", 0xffff55, true);
                left += (p.width)("> ");
                p.text(left, ty, &text, WHITE, true);
                p.draw.push(Draw::Fill([left, ty + 8., (p.width)(&text), 1.], 0xffffffff));
                p.text(left + (p.width)(&text), ty, " <", 0xffff55, true);
            } else {
                p.button(a, y + 104., 228., &format!("Push to Talk: {key}"), Action::Rebind, true, "Press to assign a key.")
            }
        }
        self.meter = if v.testing { ((v.level_db + 127.) / 127.).clamp(0., 1.).max(self.meter - 0.025) } else { 0. };
        p.slider(
            a,
            y + 125.,
            228.,
            Slider::Threshold,
            s.threshold,
            &format!("Voice Activation Threshold: {} dB", s.threshold),
            voice,
            self.meter,
        );
        p.button(
            a,
            y + 146.,
            228.,
            ["3D Audio: Normal", "3D Audio: Reduced", "3D Audio: OFF"][v.audio as usize],
            Action::Audio,
            true,
            "",
        );
        p.button(a, y + 167., 113., "Select Microphone", Action::Page(Page::Mic), true, "");
        p.button(x + 125., y + 167., 113., "Select Speaker", Action::Page(Page::Speaker), true, "");
        if self.outside {
            p.button(a, y + 188., 228., "Back", Action::Close, true, "")
        }
        if let Some(e) = &v.test_error {
            p.center(x + 124., y + if self.outside { 210. } else { 198. }, &p.fit(e, 240.), RED, true)
        }
    }
    fn list(&mut self, p: &mut Paint, w: f32, h: f32, v: &View, group: Option<&GroupRow>) {
        let vol = self.page == Page::Volumes;
        let x = ((w - 236.) / 2.).trunc() + 2.;
        let y = 32.;
        let units = (((h - if vol { 104. } else { 112. }) / 18.).floor() as i32).max(if vol { 4 } else { 3 });
        let inner = 18. * units as f32;
        let footer = if vol { 8. } else { 32. };
        let bottom = y + 16. + inner;
        let by = bottom + 5.;
        let top = y + if vol { 32. } else { 16. };
        let height = bottom - top;
        let (texture, title) = match self.page {
            Page::Groups => ("gui_join_group", "Join or Create Group"),
            Page::Members => ("gui_group", "Group Management"),
            Page::Mic => ("gui_audio_devices", "Select Microphone"),
            Page::Speaker => ("gui_audio_devices", "Select Speaker"),
            _ => ("gui_volumes", "Adjust Volumes"),
        };
        p.tex(texture, x, y, 236., 16., 0., 0.);
        for i in 0..units {
            p.tex(texture, x, y + 16. + 18. * i as f32, 236., 18., 0., 16.)
        }
        p.tex(texture, x, bottom, 236., footer, 0., 34.);
        let cx = (w / 2.).floor();
        if self.page == Page::Members
            && let Some(g) = group
        {
            let name = if g.kind == 0 { g.name.clone() } else { format!("{} ({})", g.name, TYPES[g.kind.clamp(0, 2) as usize]) };
            p.center(x + 118., y + 5., &p.fit(&name, 220.), INK, false)
        } else {
            p.center(if self.page == Page::Groups { x + 118. } else { cx }, y + 5., title, INK, false)
        }
        if vol {
            p.tex(texture, x + 10., y + 20., 12., 12., 236., 0.);
            self.edit(p, [x + 28., y + 22., 196., 16.], Field::Search, &self.search);
        }
        let filter = self.search.to_lowercase();
        let members: Vec<_> = v
            .players
            .iter()
            .filter(|player| {
                if vol { !player.own && player.name.to_lowercase().contains(&filter) } else { player.group == group.map(|g| g.id) }
            })
            .collect();
        let other = vol && filter.is_empty();
        let rows = match self.page {
            Page::Groups => v.groups.len(),
            Page::Mic | Page::Speaker => v.devices.len(),
            _ => members.len() + usize::from(other),
        };
        self.limit = (rows as f32 * 36. + 8. - height).max(0.);
        self.scroll = self.scroll.clamp(0., self.limit);
        let clip = [x + 7., top, 222., height];
        p.clip = Some(clip);
        p.draw.push(Draw::Clip(clip));
        let left = x + 11.;
        let row_width = if self.limit > 0. { 206. } else { 214. };
        if rows == 0 {
            p.center(
                cx,
                top + (height / 2.).floor() - 4.,
                match self.page {
                    Page::Groups => "No existing groups",
                    Page::Mic => "No microphones available",
                    Page::Speaker => "No speakers available",
                    Page::Members => "Empty group",
                    _ => "Couldn't find any players with that name",
                },
                0xaaaaaa,
                true,
            )
        }
        for i in 0..rows {
            let ry = top + 4. + i as f32 * 36. - self.scroll.floor();
            if ry + 32. <= top || ry >= bottom {
                continue;
            }
            let r = [left, ry, row_width, 32.];
            let hover = p.hit(r);
            match self.page {
                Page::Groups => {
                    let g = &v.groups[i];
                    let hint = if g.members.is_empty() {
                        "Empty group".into()
                    } else {
                        format!("Group members:\n{}", g.members.join("\n"))
                    };
                    let lit = p.area(r, Action::Join(g.id), true, &hint);
                    p.draw.push(Draw::Fill(r, if lit { 0xff5a5a5a } else { 0xff4a4a4a }));
                    let shift = if g.has_password {
                        p.icon("lock", left + 4., ry + 8., false);
                        20.
                    } else {
                        0.
                    };
                    let label = p.fit(&g.name, row_width - 12. - shift);
                    p.text(left + 4. + shift, ry + 12., &label, WHITE, false);
                    let cols = ((row_width - 12. - shift - (p.width)(&label)) / 13.).max(0.) as usize;
                    for (k, m) in v.players.iter().filter(|m| m.group == Some(g.id)).take(cols * 2).enumerate() {
                        p.draw.push(Draw::Face(
                            m.id,
                            [left + row_width - 16. - (k / 2) as f32 * 13., ry + 3. + (k % 2) as f32 * 13., 12., 12.],
                        ))
                    }
                }
                Page::Mic | Page::Speaker => {
                    let name = &v.devices[i];
                    let selected = *name == v.selected;
                    let lit = p.area(r, Action::Device(i), true, "");
                    p.draw.push(Draw::Fill(
                        r,
                        if selected {
                            0xff282828
                        } else if lit {
                            0xff5a5a5a
                        } else {
                            0xff4a4a4a
                        },
                    ));
                    if selected {
                        p.icon("device_selected", left + 4., ry + 8., false)
                    }
                    let label = if name.is_empty() { "System Default" } else { name.as_str() };
                    let space = row_width - if selected && (hover || v.testing) { 54. } else { 28. };
                    let scale = (space / (p.width)(label).max(1.)).min(1.);
                    p.draw.push(Draw::Scaled(label.into(), [left + 24., ry + 16. - 4.5 * scale], scale));
                    if scale < 0.75 && hover {
                        p.tip = Some(label.into())
                    }
                    if selected && (hover || v.testing) {
                        if self.page == Page::Mic {
                            p.image(
                                left + row_width - 24.,
                                ry + 6.,
                                "microphone_button",
                                !v.testing,
                                Action::Test,
                                true,
                                if v.testing {
                                    "Press to disable microphone testing."
                                } else {
                                    "Press to enable microphone testing."
                                },
                            )
                        } else {
                            p.image(
                                left + row_width - 24.,
                                ry + 6.,
                                "test_speaker",
                                false,
                                Action::SpeakerTest,
                                !v.testing,
                                "Press to play a test sound.",
                            )
                        }
                    }
                }
                _ => {
                    p.draw.push(Draw::Fill(r, 0xff4a4a4a));
                    let m = if i == 0 && other { None } else { Some(members[i - usize::from(other)]) };
                    let (id, label, n) = if let Some(m) = m {
                        if !vol && m.talking && !m.disabled {
                            p.draw.push(Draw::Texture("talk_outline", [0., 0., 10., 10.], [left + 4., ry + 4., 24., 24.]))
                        }
                        let inset = if vol { 0. } else { 2. };
                        let face = [left + 4. + inset, ry + 4. + inset, 24. - inset * 2., 24. - inset * 2.];
                        p.draw.push(Draw::Face(m.id, face));
                        if !vol && m.disabled {
                            p.draw.push(Draw::Texture("speaker_small_off", [0., 0., 16., 16.], face))
                        }
                        (m.id, m.name.as_str(), m.percent)
                    } else {
                        p.draw.push(Draw::Texture("other_volume", [0., 0., 16., 16.], [left + 4., ry + 4., 24., 24.]));
                        if hover && p.mouse[0] < left + 96. {
                            p.tip = Some("The volume of any sound not listed below.".into())
                        }
                        (0, "Other", v.other)
                    };
                    let short = p.fit(label, row_width - if vol { 140. } else { 92. });
                    p.text(left + 32., ry + 12., &short, WHITE, false);
                    if short != label && hover {
                        p.tip = Some(label.into())
                    }
                    let value = if n == 0 {
                        "Muted".into()
                    } else if n > 100 {
                        format!("Amplification: +{}%", n - 100)
                    } else {
                        format!("Amplification: {}%", n - 100)
                    };
                    if !m.is_some_and(|m| m.own)
                        && (vol || hover || self.drag.is_some_and(|d| d.action == Action::Slide(Slider::Player(id))))
                    {
                        let sw = if vol { 100. } else { (row_width - 40. - (p.width)(&short)).clamp(48., 100.) };
                        p.slider(left + row_width - sw - 4., ry + 6., sw, Slider::Player(id), n, &value, true, 0.)
                    }
                }
            }
        }
        p.clip = None;
        p.draw.push(Draw::EndClip);
        if self.limit > 0. {
            let ht = thumb_height(height, self.limit);
            let x = x + 222.;
            let ty = top + ((height - ht) * self.scroll / self.limit).round();
            p.draw.push(Draw::Fill([x, top, 6., height], 0xff000000));
            p.draw.push(Draw::Fill([x, ty, 6., ht], 0xff808080));
            p.draw.push(Draw::Fill([x, ty, 5., ht - 1.], 0xffc0c0c0));
            p.area([x, top, 6., height], Action::Slide(Slider::Scroll), true, "");
        }
        match self.page {
            Page::Groups => p.button(x + 7., by, 222., "Create Group", Action::Page(Page::Create), true, ""),
            Page::Members => {
                p.mute(v, x + 7., by);
                p.disable(v, x + 30., by);
                p.image(
                    x + 53.,
                    by,
                    "group_hud_button",
                    v.group_hud,
                    Action::GroupHud,
                    v.settings.hud,
                    if v.group_hud { "Press to hide the group chat HUD." } else { "Press to show the group chat HUD." },
                );
                p.image(x + 209., by, "leave", false, Action::Leave, true, "Press to leave the group.");
            }
            Page::Mic | Page::Speaker => {
                p.button(x + 7., by, 222., "Back", Action::Page(Page::Settings), true, "");
                if let Some(e) = &v.test_error {
                    p.center(cx, by + 25., &p.fit(e, 230.), RED, true)
                }
            }
            _ => {}
        }
    }
}
fn thumb_height(h: f32, limit: f32) -> f32 {
    (h * h / (h + limit)).floor().clamp(16., h - 4.)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn view() -> View {
        View {
            settings: Settings::default(),
            connected: false,
            groups_enabled: false,
            groups: vec![],
            players: vec![],
            level_db: -127.,
            other: 100,
            ptt: "Caps Lock".into(),
            group_hud: true,
            audio: 0,
            devices: vec![String::new(), "Other device".into()],
            selected: String::new(),
            testing: false,
            test_error: None,
        }
    }
    fn draw(m: &mut Menu, v: &View) -> Vec<Draw> {
        m.draw(v, [640., 360.], [0., 0.], &|s| s.chars().count() as f32 * 6.)
    }
    fn start(page: Page) -> Menu {
        let mut m = Menu::default();
        m.open(None);
        m.go(page);
        m
    }
    #[test]
    fn layout_matches_java_and_disconnected_server() {
        let mut m = start(Page::Home);
        let mut v = view();
        draw(&mut m, &v);
        assert_eq!(m.hit_rect(&Action::Page(Page::Settings)), Some([228., 163., 75., 20.]));
        assert!(m.hit_rect(&Action::Page(Page::Groups)).is_none());
        assert!(m.hit_rect(&Action::Mute).is_none());
        assert_eq!(m.hit_rect(&Action::Hide), Some([391., 192., 20., 20.]));
        v.connected = true;
        v.groups_enabled = true;
        v.settings.mode = Mode::Voice;
        draw(&mut m, &v);
        assert_eq!(m.hit_rect(&Action::Page(Page::Groups)), Some([337., 163., 75., 20.]));
        assert!(m.hit_rect(&Action::Mute).is_some());
    }
    #[test]
    fn dragging_past_edges_and_release() {
        let mut m = start(Page::Settings);
        let mut v = view();
        draw(&mut m, &v);
        assert!(m.hit_rect(&Action::Slide(Slider::Threshold)).is_none());
        assert_eq!(m.hit([320., 97.]), Some(Action::Set(Slider::Volume, 150)));
        assert_eq!(m.drag_to([800., 400.]), Some(Action::Set(Slider::Volume, 300)));
        m.release();
        assert_eq!(m.drag_to([0.; 2]), None);
        v.settings.mode = Mode::Voice;
        draw(&mut m, &v);
        assert!(m.hit_rect(&Action::Rebind).is_none());
        assert_eq!(m.hit([206., 197.]), Some(Action::Set(Slider::Threshold, -127)));
        assert_eq!(m.drag_to([520., 197.]), Some(Action::Set(Slider::Threshold, 0)));
        for percent in 1..=1585 {
            assert_eq!(Slider::Gain.value(Slider::Gain.position(percent)), percent)
        }
    }
    #[test]
    fn settings_listening_and_device_navigation() {
        let mut m = start(Page::Settings);
        m.act(Action::Rebind);
        assert!(m.key("key.keyboard.escape", false).is_none());
        assert_eq!(m.rebind.take().as_deref(), Some("key.keyboard.unknown"));
        assert!(m.open);
        m.go(Page::Speaker);
        draw(&mut m, &view());
        assert!(m.hit_rect(&Action::Device(1)).is_some());
        assert_eq!(m.key("key.keyboard.escape", false), Some(Action::Page(Page::Settings)));
    }
    #[test]
    fn group_creation_password_and_key_handling() {
        let mut m = start(Page::Create);
        let mut v = view();
        v.connected = true;
        v.groups_enabled = true;
        draw(&mut m, &v);
        assert!(m.hit_rect(&Action::Create).is_none());
        for c in "   Builders".chars() {
            m.char_typed(c)
        }
        assert_eq!(m.name, "Builders");
        let tab = m.key("key.keyboard.tab", false).unwrap();
        m.act(tab);
        for _ in 0..26 {
            m.char_typed('x')
        }
        assert_eq!(m.password.len(), 24);
        assert_eq!(m.key("key.keyboard.enter", false), Some(Action::Create));
        m.act(Action::Kind);
        assert_eq!(m.kind, 1);
        m.go(Page::Password);
        assert!(m.password.is_empty());
        m.joining = Some(17);
        for _ in 0..34 {
            m.char_typed('z')
        }
        assert_eq!(m.join_password.len(), 32);
        assert_eq!(m.key("key.keyboard.enter", false), Some(Action::JoinWithPassword));
        m.close();
        assert!(m.join_password.is_empty());
        assert_eq!(m.joining, None);
    }
    #[test]
    fn searches_and_clips_player_rows() {
        let mut m = start(Page::Volumes);
        let mut v = view();
        for id in 1..=20 {
            v.players.push(Player {
                id,
                name: format!("Alex{id}"),
                group: None,
                disabled: false,
                talking: false,
                percent: 100,
                own: false,
            })
        }
        draw(&mut m, &v);
        assert!(m.hit_rect(&Action::Slide(Slider::Player(20))).is_none());
        m.scroll_by(-80);
        draw(&mut m, &v);
        assert!(m.hit_rect(&Action::Slide(Slider::Player(20))).is_some());
        m.act(Action::Focus(Field::Search));
        for c in "aLEX20".chars() {
            m.char_typed(c)
        }
        draw(&mut m, &v);
        assert!(m.hit_rect(&Action::Slide(Slider::Player(20))).is_some());
        assert_eq!(m.hit_rect(&Action::Slide(Slider::Player(0))), None);
        assert_eq!(m.scroll, 0.);
    }
}
