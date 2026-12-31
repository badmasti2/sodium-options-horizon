use crate::better_f3 as bf;
#[derive(Clone, Copy, Default, PartialEq)]
enum DebugPage {
    #[default]
    Home,
    General,
    List,
    Add,
    Edit,
    Color(usize),
}
#[derive(Default)]
struct DebugEditor {
    page: DebugPage,
    side: usize,
    selected: Option<usize>,
    original: Option<bf::Module>,
    layout: bf::Layout,
    hex: String,
    adding: usize,
    dropdown: bool,
    list_scroll: f64,
}
#[derive(Clone, Copy)]
enum DebugAction {
    General,
    Side(usize),
    Select(usize),
    Move(usize, isize),
    Remove,
    Add,
    Dropdown,
    Pick(usize),
    Edit,
    Color(usize),
    Sample(u32),
    Toggle(u32),
    Extra(usize),
    ResetSetting(Row),
    Reset,
    Back,
    Done,
}

impl Menu {
    fn in_debug_menu(&self) -> bool {
        self.page == "video" && self.group == crate::catalog::DEBUG && self.from_mods
    }
    fn debug_press(&mut self, host: &dyn ClientHost, a: DebugAction) {
        use DebugAction::*;
        let ed = &mut self.debug_ui;
        let old = ed.page;
        let side = &mut ed.layout.0[ed.side];
        let selected = ed.selected.filter(|i| *i < side.len());
        match a {
            General => ed.page = DebugPage::General,
            ResetSetting(row) => {
                if let Some(value) = row
                    .key
                    .strip_prefix("m.")
                    .and_then(crate::preference_default)
                {
                    self.put(row.key, value);
                }
            }
            Side(i) => {
                ed.side = i;
                ed.layout = bf::layout().clone();
                ed.selected = None;
                ed.page = DebugPage::List;
            }
            Select(i) => ed.selected = Some(i),
            Move(i, step) => {
                let j = i.saturating_add_signed(step);
                if i < side.len() && j < side.len() {
                    side.swap(i, j);
                    ed.selected = Some(j);
                    let scroll = &mut self.scroll[1];
                    let y = j as f64 * 36.;
                    let bottom = y + 40. - scroll.view.3 as f64;
                    scroll.set(scroll.pos.max(bottom).min(y));
                }
            }
            Remove => {
                if let Some(i) = selected {
                    side.remove(i);
                    ed.selected = None;
                }
            }
            Add => {
                ed.adding = 10;
                ed.dropdown = false;
                ed.page = DebugPage::Add;
            }
            Dropdown => {
                ed.dropdown = !ed.dropdown;
                self.scroll[1].set(0.);
                self.hits.clear();
            }

            Pick(id) => {
                if id < bf::MODULES.len() {
                    ed.adding = id;
                    ed.dropdown = false;
                    self.scroll[1].set(0.);
                    self.hits.clear();
                }
            }
            Edit => {
                if let Some(i) = selected {
                    ed.original = Some(side[i]);
                    ed.page = DebugPage::Edit;
                }
            }
            Toggle(mask) => {
                if let Some(i) = selected {
                    side[i].hidden ^= mask;
                }
            }
            Extra(field) => {
                if let Some(i) = selected {
                    side[i].option = side[i].step(field);
                }
            }
            Color(c) => {
                if let Some(i) = selected {
                    ed.hex = format!("{:06X}", side[i].colors[c]);
                    ed.page = DebugPage::Color(c);
                }
            }
            Sample(rgb) => ed.hex = format!("{rgb:06X}"),
            Reset => match ed.page {
                DebugPage::List => {
                    *side = bf::Layout::default().0[ed.side].clone();
                    ed.selected = None;
                }
                DebugPage::Edit => {
                    if let Some(i) = selected {
                        side[i] = bf::Module::new(side[i].id);
                    }
                }
                DebugPage::Color(c) => {
                    if let Some(i) = selected {
                        ed.hex = format!("{:06X}", bf::Module::new(side[i].id).colors[c]);
                    }
                }
                _ => (),
            },
            Back | Done => match old {
                DebugPage::Home => self.pending.go = Some("back"),
                DebugPage::General => {
                    ed.page = DebugPage::Home;
                    if matches!(a, Done) {
                        self.apply(host);
                    } else {
                        self.edits.clear();
                    }
                }
                DebugPage::Add => {
                    if matches!(a, Done) && side.len() < bf::MAX {
                        side.push(bf::Module::new(ed.adding));
                        ed.selected = Some(side.len() - 1);
                        ed.list_scroll = f64::MAX;
                    }
                    ed.page = DebugPage::List;
                }
                DebugPage::List => {
                    if matches!(a, Done) {
                        let text = ed.layout.save();
                        host.set_setting(crate::ID, bf::SETTING, &text);
                        bf::load(&text);
                    }
                    ed.page = DebugPage::Home;
                }
                DebugPage::Color(c) => {
                    if matches!(a, Done)
                        && let Some(i) = selected
                    {
                        if ed.hex.len() != 6 {
                            return;
                        }
                        let Ok(rgb) = u32::from_str_radix(&ed.hex, 16) else {
                            return;
                        };
                        side[i].colors[c] = rgb;
                    }
                    ed.page = DebugPage::Edit;
                }
                _ => {
                    if old == DebugPage::Edit
                        && matches!(a, Back)
                        && let (Some(i), Some(m)) = (selected, ed.original.take())
                    {
                        side[i] = m;
                    }
                    ed.page = DebugPage::List;
                }
            },
        }
        if self.debug_ui.page != old {
            if old == DebugPage::List {
                self.debug_ui.list_scroll = self.scroll[1].pos;
            }
            if self.debug_ui.page == DebugPage::List && old == DebugPage::Home {
                self.debug_ui.list_scroll = 0.;
            }
            self.hits.clear();
            self.scroll[1] = Scroll::default();
            self.hovered = None;
        }
    }

    fn debug_key(&mut self, host: &dyn ClientHost, key: &str, flags: u32) {
        use DebugAction::*;
        let ed = &mut self.debug_ui;
        let item = ed.selected;
        let cmd = match key {
            "escape" if ed.page == DebugPage::Add && ed.dropdown => Dropdown,
            "escape" => Back,
            "enter" | "keypad.enter" if ed.page == DebugPage::List && item.is_some() => Edit,
            "enter" | "keypad.enter" => Done,
            "backspace" | "delete" if matches!(ed.page, DebugPage::Color(_)) => {
                if flags & 2 != 0 || key == "delete" {
                    ed.hex.clear()
                } else {
                    ed.hex.pop();
                }
                return;
            }
            "up" | "down" if ed.page == DebugPage::List && !ed.layout.0[ed.side].is_empty() => {
                let delta = if key == "up" { -1 } else { 1 };
                let i = item.unwrap_or(0);
                if flags & 1 != 0 {
                    Move(i, delta)
                } else {
                    let j = if item.is_none() {
                        0
                    } else {
                        i.saturating_add_signed(delta)
                            .min(ed.layout.0[ed.side].len() - 1)
                    };
                    let scroll = &mut self.scroll[1];
                    let y = j as f64 * 36.;
                    scroll.set(scroll.pos.max(y + 40. - scroll.view.3 as f64).min(y));
                    Select(j)
                }
            }
            "up" | "down" | "page.up" | "page.down" => {
                let scroll = &mut self.scroll[1];
                let step = if key.starts_with("page") {
                    scroll.view.3 as f64
                } else {
                    20.
                };
                scroll.set(scroll.pos + if key.ends_with("up") { -step } else { step });
                return;
            }
            _ => return,
        };
        self.debug_press(host, cmd);
        self.pending.click = true;
    }

    fn debug_screen(&mut self, d: &mut dyn DrawContext, p: Point, w: f32, h: f32) {
        use DebugAction::*;
        let x = (w / 2.).floor();
        let y = (h / 4.).floor().max(30.);
        let page = self.debug_ui.page;
        let button = |cmd| Action::Debug(cmd);
        let bottom = h - 50.;
        if page == DebugPage::Home {
            for (b, text, a) in [
                (
                    Rect(x - 130., y - 24., 260., 20.),
                    "General Settings",
                    General,
                ),
                (Rect(x - 130., y, 120., 20.), "Left Modules", Side(0)),
                (Rect(x + 10., y, 120., 20.), "Right Modules", Side(1)),
                (Rect(x - 130., bottom, 260., 20.), "Done", Done),
            ] {
                self.vanilla(d, p, b, text, button(a), true);
            }
            return;
        }
        let side = self.debug_ui.side;
        let selected = self.debug_ui.selected;
        let module = selected.and_then(|i| self.debug_ui.layout.0[side].get(i).copied());
        let title = match page {
            DebugPage::General => "BetterF3",
            DebugPage::Add => "Add Module",
            DebugPage::Edit => module.map_or("Edit Module", |m| bf::MODULES[m.id].0),
            DebugPage::Color(_) => "Color",
            _ => "Edit Modules",
        };
        shadow(d, title, Rect(0., 14., w, 20.), WHITE);
        if page == DebugPage::General {
            let rows = GROUPS[crate::catalog::DEBUG].tabs[0].1;
            let view = Rect(0., 36., w, (h - 74.).max(1.));
            self.scroll[1].layout(view, rows.len() as f32 * 24. + 6.);
            let top = 39. - self.scroll[1].offset();
            let width = (w - 32.).min(380.).floor();
            let left = x - (width * 0.5).floor();
            fill(d, view, 0x55000000);
            if d.push_clip(view.data()).is_ok() {
                for (i, &row) in rows.iter().enumerate() {
                    let y = top + i as f32 * 24.;
                    if y >= view.bottom() || y + 20. <= view.1 {
                        continue;
                    }
                    let control = Rect(left + width - 156., y, 102., 20.);
                    let reset = Rect(left + width - 50., y, 50., 20.);
                    let changed = row
                        .key
                        .strip_prefix("m.")
                        .and_then(crate::preference_default)
                        .is_some_and(|raw| self.get(row.key) != raw);
                    let name = if row.key == "m.better_f3" {
                        "Disable Mod"
                    } else {
                        row.name
                    };
                    let name = crop(d, name, width - 161.);
                    d.text(
                        &name,
                        [left, y + 6.],
                        if self.edits.contains_key(row.key) {
                            0xffffff55
                        } else {
                            WHITE
                        },
                        true,
                    );
                    let (value, color) = match row.kind {
                        Kind::Check => {
                            let value = self.on(row.key) ^ (row.key == "m.better_f3");
                            (
                                if value { "Yes" } else { "No" }.into(),
                                if value { 0xff55ff55 } else { 0xffff5555 },
                            )
                        }
                        _ => (self.display(row), WHITE),
                    };
                    frame(d, control, control.contains(p), true);
                    if let Kind::Range(lo, hi, _, _) = row.kind {
                        let t = ((self.number(row) - lo) as f32 / (hi - lo) as f32).clamp(0., 1.);
                        let bar = Rect(control.0 + 6., y + 16., 90., 2.);
                        fill(d, bar, 0xff222222);
                        fill(d, Rect(bar.0, bar.1, (bar.2 * t).round(), bar.3), ACCENT);
                    }
                    shadow(d, &value, control, color);
                    self.add(control.intersect(view), Action::Control(row));
                    frame(d, reset, reset.contains(p), changed);
                    shadow(d, "Reset", reset, if changed { WHITE } else { GREY });
                    if changed {
                        self.add(reset.intersect(view), button(ResetSetting(row)));
                    }
                }
                let _ = d.pop_clip();
            }
            self.list_bar(d, 1);
            for (i, (label, a)) in [
                ("Cancel", button(Back)),
                ("Defaults", Action::Defaults),
                ("Save & Quit", button(Done)),
            ]
            .into_iter()
            .enumerate()
            {
                self.vanilla(
                    d,
                    p,
                    Rect(x - 154. + 104. * i as f32, h - 28., 100., 20.),
                    label,
                    a,
                    true,
                );
            }
            return;
        }
        if let DebugPage::Color(_) = page {
            let rgb = u32::from_str_radix(&self.debug_ui.hex, 16).unwrap_or(0);
            let top = (h * 0.5 - 53.).max(35.);
            let b = Rect(x - 80., top, 160., 20.);
            fill(d, b, 0xff000000);
            border(d, b, WHITE);
            fill(d, Rect(x - 77., top + 3., 14., 14.), rgb | 0xff000000);
            shadow(d, &format!("#{}_", self.debug_ui.hex), b, WHITE);
            for (i, rgb) in bf::PALETTE.into_iter().enumerate() {
                let b = Rect(
                    x - 80. + 20. * (i % 8) as f32,
                    top + 25. + 20. * (i / 8) as f32,
                    19.,
                    19.,
                );
                fill(d, b, rgb | 0xff000000);
                border(d, b, if b.contains(p) { WHITE } else { 0xff555555 });
                self.add(b, button(Sample(rgb)));
            }
            shadow(
                d,
                "Type six hex digits or choose a color",
                Rect(0., top + 65., w, 17.),
                GREY,
            );
        } else {
            let entries = self.debug_ui.layout.0[side].len();
            let count = match page {
                DebugPage::List => entries,
                DebugPage::Add => {
                    if self.debug_ui.dropdown {
                        bf::MODULES.len()
                    } else {
                        0
                    }
                }
                DebugPage::Edit => module.map_or(0, |m| {
                    1 + m.extra_fields() + m.color_names().len() + bf::MODULES[m.id].1.len()
                }),
                _ => 0,
            };
            let row = if page == DebugPage::List { 36. } else { 24. };
            let start = if page == DebugPage::Add { 60. } else { 32. };
            let view = Rect(0., start, w, (h - start - 64.).max(1.));
            let wide = (w - 32.).min(308.);
            let left = x - wide * 0.5;
            if page == DebugPage::Add {
                d.text("Module Name", [left, 42.], WHITE, true);
                let dropdown = Rect(left + wide - 150., 36., 150., 20.);
                let label = bf::MODULES[self.debug_ui.adding].0;
                self.vanilla(d, p, dropdown, label, button(Dropdown), true);
                d.text(
                    if self.debug_ui.dropdown { "^" } else { "v" },
                    [dropdown.right() - 13., 42.],
                    WHITE,
                    true,
                );
            }
            self.scroll[1].layout(view, count as f32 * row + 8.);
            if page == DebugPage::List && self.debug_ui.list_scroll > 0. {
                self.scroll[1].set(std::mem::take(&mut self.debug_ui.list_scroll));
            }
            let top = view.1 + 4. - self.scroll[1].offset();
            fill(d, view, 0x55000000);
            if d.push_clip(view.data()).is_ok() {
                for i in 0..count {
                    let y = top + i as f32 * row;
                    let b = Rect(left, y, wide, row - 4.);
                    let visible = b.intersect(view);
                    if visible.3 <= 0. {
                        continue;
                    }
                    if page == DebugPage::List {
                        let m = self.debug_ui.layout.0[side][i];
                        if Some(i) == selected {
                            fill(d, b, 0xff000000);
                            border(d, b, GREY);
                        } else if b.contains(p) {
                            fill(d, b, 0x40000000);
                        }
                        self.add(visible, button(Select(i)));
                        if visible.contains(p) {
                            let icon = Rect(left, y, 32., 32.);
                            fill(d, icon, 0xa0909090);
                            for (dir, off, s, id) in
                                [(-1, 0., "^", "move_up"), (1, 16., "v", "move_down")]
                            {
                                if (dir < 0 && i == 0) || (dir > 0 && i + 1 == count) {
                                    continue;
                                }
                                let a = Rect(left, y + off, 16., 16.);
                                let hover = a.contains(p);
                                let key = format!(
                                    "gui/sprites/server_list/{id}{}",
                                    if hover { "_highlighted" } else { "" }
                                );
                                if !d.sprite(&key, [0., 0., 32., 32.], icon.data(), None) {
                                    shadow(d, s, a, if hover { ACCENT } else { WHITE });
                                }
                                self.add(a.intersect(view), button(Move(i, dir)));
                            }
                        }
                        let name = bf::MODULES[m.id].0;
                        d.text(
                            name,
                            [left + 35., y + 1.],
                            if m.hidden & bf::DISABLED == 0 {
                                WHITE
                            } else {
                                GREY
                            },
                            true,
                        );
                        let [a, b, c, g, z] = m.colors;
                        let sample: &[(&str, u32)] = match m.id {
                            1 => &[("60 fps  ", a), ("40 fps  ", b), ("10 fps", c)],
                            4 => &[
                                ("X", c),
                                ("Y", g),
                                ("Z", z),
                                (": ", a),
                                ("100 ", c),
                                ("200 ", g),
                                ("300", z),
                            ],
                            10 => &[],
                            _ => &[("Name: ", a), ("Value", b)],
                        };
                        let mut sx = left + 43.;
                        for &(t, color) in sample {
                            d.text(t, [sx, y + 13.], 0xff000000 | color, true);
                            sx += d.text_width(t);
                        }
                    } else if page == DebugPage::Add {
                        let choice = Rect(b.right() - 150., b.1, 150., b.3);
                        frame(d, choice, choice.contains(p), true);
                        shadow(
                            d,
                            bf::MODULES[i].0,
                            choice,
                            if i == self.debug_ui.adding {
                                ACCENT
                            } else {
                                WHITE
                            },
                        );
                        self.add(choice.intersect(view), button(Pick(i)));
                    } else if let Some(m) = module {
                        let n = m.color_names().len();
                        let (label, cmd, value, color) = if i > 0 && i <= n {
                            (
                                m.color_names()[i - 1],
                                Color(i - 1),
                                format!("#{:06X}", m.colors[i - 1]),
                                m.colors[i - 1] | 0xff000000,
                            )
                        } else if i > n && i <= n + m.extra_fields() {
                            let field = i - n - 1;
                            let (label, value) = match (m.id, field) {
                                (10, _) => ("Empty Lines Count", m.spaces().to_string()),
                                (12, 0) => (
                                    "Memory Color Toggle",
                                    match m.option & 3 {
                                        1 => "Yes",
                                        2 => "No",
                                        _ => "Default",
                                    }
                                    .to_owned(),
                                ),
                                _ => (
                                    "Time Format",
                                    match m.option >> 2 {
                                        1 => "HH:mm:ss",
                                        2 => "hh:mm:ss a",
                                        3 => "HH:mm",
                                        4 => "HH:mm:ss.SSS",
                                        5 => "Date + Time",
                                        _ => "Default",
                                    }
                                    .to_owned(),
                                ),
                            };
                            (label, Extra(field), value, WHITE)
                        } else {
                            let (label, mask) = if i == 0 {
                                ("Enable Module", bf::DISABLED)
                            } else {
                                let index = i - 1 - n - m.extra_fields();
                                (bf::MODULES[m.id].1[index], 1 << index)
                            };
                            let on = m.hidden & mask == 0;
                            (
                                label,
                                Toggle(mask),
                                if on { "Yes" } else { "No" }.into(),
                                if on { 0xff55ff55 } else { 0xffff5555 },
                            )
                        };
                        let text = crop(d, label, wide - 98.);
                        d.text(&text, [left, y + 6.], WHITE, true);
                        let edit = Rect(b.right() - 92., y, 92., 20.);
                        frame(d, edit, edit.contains(p), true);
                        shadow(d, &value, edit, color);
                        self.add(visible, button(cmd));
                    }
                }
                let _ = d.pop_clip();
            }
            self.list_bar(d, 1);
            if page == DebugPage::List {
                for (i, (label, cmd, ok)) in [
                    ("Delete Module", Remove, module.is_some()),
                    ("Edit Module", Edit, module.is_some()),
                    ("Add Module", Add, entries < bf::MAX),
                ]
                .into_iter()
                .enumerate()
                {
                    self.vanilla(
                        d,
                        p,
                        Rect(x - 154. + 104. * i as f32, bottom, 100., 20.),
                        label,
                        button(cmd),
                        ok,
                    );
                }
                self.vanilla(
                    d,
                    p,
                    Rect(x - 154., h - 26., 308., 20.),
                    "Done",
                    button(Done),
                    true,
                );
                self.vanilla(
                    d,
                    p,
                    Rect(w - 60., 6., 56., 20.),
                    "Reset",
                    button(Reset),
                    true,
                );
                return;
            }
        }
        if page != DebugPage::Add {
            self.vanilla(
                d,
                p,
                Rect(x - 154., h - 26., 100., 20.),
                "Reset",
                button(Reset),
                true,
            );
        }
        self.vanilla(
            d,
            p,
            Rect(x - 50., h - 26., 100., 20.),
            "Cancel",
            button(Back),
            true,
        );
        self.vanilla(
            d,
            p,
            Rect(x + 54., h - 26., 100., 20.),
            "Done",
            button(Done),
            !matches!(page, DebugPage::Color(_)) || self.debug_ui.hex.len() == 6,
        );
    }
}
