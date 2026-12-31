#[derive(Default)]
pub(super) struct Shaders {
    packs: Vec<(String, String, bool)>,
    selected: Option<usize>,
    current: String,
    enabled: bool,
    pub(super) in_world: bool,
    pub(super) hidden: bool,
    center: bool,
    added: Option<String>,
    notice: Option<(&'static str, u32, Instant)>,
}

impl Shaders {
    pub(super) fn load(
        &mut self,
        mut packs: Vec<(String, String, bool)>,
        current: &str,
        last: &str,
    ) {
        let first = self.packs.is_empty();
        let added = self.added.take();
        let previous = self.selected.and_then(|i| self.packs.get(i));
        let key = if current.is_empty() { last } else { current };
        match crate::features::number("iris_order") {
            1 => packs.sort_by_cached_key(|p| p.1.to_lowercase()),
            2 => packs.sort_by_cached_key(|p| std::cmp::Reverse(p.1.to_lowercase())),
            3 => packs.sort_by_key(|p| p.0 != key),
            _ => {}
        }
        self.enabled = !current.is_empty();
        self.selected = added
            .as_ref()
            .and_then(|name| packs.iter().position(|p| &p.1 == name))
            .or_else(|| {
                previous
                    .filter(|_| current.is_empty())
                    .and_then(|old| packs.iter().position(|p| p.0 == old.0))
            })
            .or_else(|| packs.iter().position(|p| p.0 == key))
            .or_else(|| (!packs.is_empty()).then_some(0));
        self.center = first || added.is_some();
        self.current = current.to_owned();
        self.packs = packs;
    }
    fn key(&self) -> Option<&str> {
        if self.enabled {
            self.selected
                .and_then(|i| self.packs.get(i))
                .map(|p| p.0.as_str())
        } else {
            Some("")
        }
    }
}

fn copy_shader(
    dir: &std::path::Path,
    src: &std::path::Path,
    valid: impl FnOnce(bool) -> bool,
) -> Result<String, &'static str> {
    use std::fs;
    let bad = "Not a compatible shader pack";
    let failed = "Could not copy shader pack";
    let name = src
        .file_name()
        .and_then(|s| s.to_str())
        .filter(|s| !s.starts_with('.') && !s.contains(['/', '\\', ':']))
        .ok_or(bad)?;
    let ext = src.extension().and_then(|s| s.to_str()).ok_or(bad)?;
    let native = ext.eq_ignore_ascii_case("hshader");
    if !(native || ext.eq_ignore_ascii_case("zip"))
        || !src.symlink_metadata().is_ok_and(|m| m.is_file())
        || !valid(native)
    {
        return Err(bad);
    }
    let mut from = fs::File::open(src).map_err(|_| failed)?;
    fs::create_dir_all(dir).map_err(|_| failed)?;
    let dest = dir.join(name);
    let mut to = fs::File::create_new(&dest).map_err(|e| {
        if e.kind() == std::io::ErrorKind::AlreadyExists {
            "A shader pack with that name already exists"
        } else {
            failed
        }
    })?;
    if std::io::copy(&mut from, &mut to).is_err() {
        drop(to);
        let _ = fs::remove_file(&dest);
        return Err(failed);
    }
    Ok(name.to_owned())
}

pub fn import_shader(
    dir: &std::path::Path,
    src: &std::path::Path,
    valid: impl FnOnce(bool) -> bool,
) {
    let result = copy_shader(dir, src, valid);
    let mut state = crate::ui();
    let shaders = &mut state.shaders;
    shaders.notice = Some(match result {
        Ok(name) => {
            shaders.added = Some(name);
            ("Shader pack added", 0xffffff55, Instant::now())
        }
        Err(msg) => (msg, 0xffff5555, Instant::now()),
    });
}

const IRIS_WIDGETS: &str = "sodium_options:iris-widgets";

fn iris_frame(d: &mut dyn DrawContext, r: Rect, hovered: bool, enabled: bool) {
    let v = if !enabled {
        46.
    } else if hovered {
        86.
    } else {
        66.
    };
    let [x, y, w, h] = r.data();
    let (hw, hh) = ((w / 2.).floor(), (h / 2.).floor());
    for (dx, u, dw) in [(0., 0., hw), (hw, 200. - (w - hw), w - hw)] {
        for (dy, t, dh) in [(0., v, hh), (hh, v + 20. - (h - hh), h - hh)] {
            if !d.sprite(IRIS_WIDGETS, [u, t, dw, dh], [x + dx, y + dy, dw, dh], None) {
                fill(
                    d,
                    r,
                    if hovered && enabled {
                        0x63999999
                    } else {
                        0x36050505
                    },
                );
                border(
                    d,
                    r,
                    if hovered && enabled {
                        WHITE
                    } else {
                        0x8ae0e0e0
                    },
                );
                return;
            }
        }
    }
}

fn iris_label(d: &mut dyn DrawContext, label: &str, cx: f32, y: f32, color: u32, bold: bool) {
    let mut text = mod_api::Text::literal(label);
    if bold {
        text.style.bold = Some(true);
    } else {
        text.style.italic = Some(true);
    }
    let width = d.text_width(label)
        + if bold {
            label.chars().count() as f32
        } else {
            0.
        };
    let _ = d.gui_paint(&[mod_api::GuiDraw::Text {
        text,
        x: (cx - (width / 2.).floor()) as i32,
        y: y as i32,
        color,
        shadow: true,
    }]);
}

impl Menu {
    fn choose_shader(&mut self, dest: Option<&'static str>) {
        let Some(key) = self.shaders.key() else {
            return;
        };
        if key != self.shaders.current {
            self.pending.shader = Some(key.into());
        }
        self.pending.refresh = dest.is_none() || self.pending.shader.is_some();
        self.pending.go = dest;
    }

    fn iris_key(&mut self, key: &str) {
        let s = &mut self.shaders;
        match key {
            "f1" if s.in_world => s.hidden = !s.hidden,
            "escape" if s.hidden => s.hidden = false,
            _ if s.hidden => (),
            "escape" => self.pending.go = Some("back"),
            "enter" | "keypad.enter" => self.choose_shader(Some("back")),
            "space" if !s.packs.is_empty() => s.enabled = !s.enabled,
            "up" | "down" if !s.packs.is_empty() => {
                let i = s.selected.unwrap_or_default();
                s.selected = Some(if key == "up" {
                    i.saturating_sub(1)
                } else {
                    (i + 1).min(s.packs.len() - 1)
                });
                s.enabled = true;
                s.center = true;
            }
            _ => (),
        }
    }

    fn preview_button(&mut self, d: &mut dyn DrawContext, p: Point, w: f32, h: f32) {
        if !self.shaders.in_world || (!self.shaders.hidden && !self.on("m.iris_preview")) {
            return;
        }
        let gap = w * 0.5 - 154.;
        let x = if gap > 100. {
            w - 50.
        } else {
            (w - gap.max(20.) * 0.5 - 10.).floor()
        };
        let b = Rect(x, h - 39., 20., 20.);
        let hover = b.contains(p);
        let u = if self.shaders.hidden { 20. } else { 0. };
        let v = if hover { 166. } else { 146. };
        if !d.sprite(IRIS_WIDGETS, [u, v, 20., 20.], b.data(), None) {
            iris_frame(d, b, hover, true);
            shadow(d, if self.shaders.hidden { "+" } else { "-" }, b, WHITE);
        }
        self.add(b, Action::Preview);
    }

    fn iris(&mut self, d: &mut dyn DrawContext, p: Point, w: f32, h: f32) {
        let cx = (w / 2.).floor();
        shadow(d, "Shader Packs", Rect(0., 2., w, 20.), WHITE);
        let (note, color) = match self.shaders.notice {
            Some((msg, color, start)) if start.elapsed().as_secs() < 5 => (msg, color),
            _ if !self.error.is_empty() => (self.error.as_str(), 0xffff5555),
            _ => ("Select", GREY),
        };
        iris_label(d, note, cx, 21., color, false);
        let width = 308f32.min(w - 50.);
        let left = cx - (width / 2.).floor();
        let view = Rect(0., 36., w, (h - 94.).max(1.));
        fill(d, view, 0x80000000);
        for y in [34., h - 57.] {
            fill(d, Rect(0., y, w, 1.), 0x66aaaaaa);
        }
        let count = self.shaders.packs.len();
        let row = crate::features::number("iris_row") as f32;
        let hint = self.on("m.iris_hint");
        let items = if count == 0 { 20. } else { count as f32 * row };
        let scroll = &mut self.scroll[1];
        scroll.layout(view, 24. + items + if hint { 20. } else { 0. });
        if self.shaders.center {
            if let Some(i) = self.shaders.selected {
                scroll.set(22. + row as f64 * (i as f64 + 0.5) - view.3 as f64 / 2.);
            }
            self.shaders.center = false;
        }
        let y = 38. - scroll.offset();
        if d.push_clip(view.data()).is_ok() {
            let toggle = Rect(left, y, width - 4., 18.);
            let enabled = self.shaders.enabled;
            let active = count > 0 || enabled;
            let label = if enabled {
                "Shaders: Enabled"
            } else if !active {
                "Shaders: No Packs Present"
            } else {
                "Shaders: Disabled"
            };
            iris_frame(d, toggle, toggle.contains(p), active);
            shadow(
                d,
                label,
                Rect(left, y - 1., width - 4., 18.),
                if active { WHITE } else { GREY },
            );
            if active {
                self.add(toggle.intersect(view), Action::Shaders);
            } else {
                let download = Rect(left, y + 20., width, 20.);
                shadow(
                    d,
                    "Download Shaders",
                    download,
                    if download.contains(p) { WHITE } else { GREY },
                );
                self.add(
                    download.intersect(view),
                    Action::Link("https://modrinth.com/shaders"),
                );
            }
            for i in 0..count {
                let b = Rect(left, y + 20. + row * i as f32, width, row);
                if b.bottom() <= view.1 || b.1 >= view.bottom() {
                    continue;
                }
                let (key, name, _) = &self.shaders.packs[i];
                let over = b.contains(p) && view.contains(p);
                if Some(i) == self.shaders.selected {
                    fill(d, b, 0xff000000);
                    border(d, b, WHITE);
                }
                if over {
                    iris_frame(d, b, true, true);
                }
                let color = if !enabled && !over {
                    0xffa2a2a2
                } else if enabled && key == &self.shaders.current && self.on("m.iris_highlight") {
                    0xfffff263
                } else {
                    WHITE
                };
                let limit = width - 8.;
                let name = if self.on("m.iris_extensions") {
                    name.as_str()
                } else {
                    name.rsplit_once('.')
                        .filter(|(_, ext)| {
                            ext.eq_ignore_ascii_case("hshader") || ext.eq_ignore_ascii_case("zip")
                        })
                        .map_or(name.as_str(), |(base, _)| base)
                };
                let name = crop(
                    d,
                    name,
                    if over {
                        limit - name.chars().count().min(50) as f32
                    } else {
                        limit
                    },
                );
                if over {
                    iris_label(
                        d,
                        &name,
                        cx - 2.,
                        b.1 + (row * 0.5).floor() - 6.,
                        color,
                        true,
                    );
                } else {
                    shadow(d, &name, Rect(left, b.1 - 2., width - 4., row), color);
                }
                self.add(b.intersect(view), Action::Pack(i));
            }
            if hint {
                iris_label(
                    d,
                    "+ Drag and Drop Shader Packs to add",
                    cx - 2.,
                    y + 24. + items,
                    GREY,
                    false,
                );
            }
            let _ = d.pop_clip();
        }
        self.list_bar(d, 1);
        let settings = self.shaders.enabled
            && self
                .shaders
                .selected
                .is_some_and(|i| self.shaders.packs[i].2);
        // Keep the preview control clear of Done even at the minimum GUI width.
        let footer = cx
            .min(w - cx - if self.shaders.in_world { 22. } else { 2. })
            .min(154.);
        let small = ((footer * 2. - 8.) / 3.).floor();
        for (b, label, action, enabled) in [
            (
                Rect(cx - footer, h - 51., footer - 2., 20.),
                "Open Shader Pack Folder...",
                Action::Go("shader_folder"),
                true,
            ),
            (
                Rect(cx + 2., h - 51., footer - 2., 20.),
                "Shader Pack Settings...",
                Action::PickPack(Some("shader_settings")),
                settings,
            ),
            (
                Rect(cx - footer, h - 27., small, 20.),
                "Cancel",
                Action::Done,
                true,
            ),
            (
                Rect(
                    cx - footer + small + 4.,
                    h - 27.,
                    2. * (footer - small) - 8.,
                    20.,
                ),
                "Apply",
                Action::PickPack(None),
                true,
            ),
            (
                Rect(cx + footer - small, h - 27., small, 20.),
                "Done",
                Action::PickPack(Some("back")),
                true,
            ),
        ] {
            iris_frame(d, b, b.contains(p), enabled);
            let text = crop(d, label, b.2 - 4.);
            shadow(d, &text, b, if enabled { WHITE } else { 0xffa0a0a0 });
            if enabled {
                self.add(b, action);
            }
        }
        if cx > 181. {
            d.text("Iris", [2., h - 10.], GREY, true);
        }
        self.preview_button(d, p, w, h);
    }
}
#[cfg(test)]
#[test]
fn shader_selection_does_not_apply_until_confirmed() {
    let mut m = Menu::default();
    m.shaders.load(
        vec![("horizon:ocean".into(), "Ocean".into(), true)],
        "",
        "horizon:ocean",
    );
    m.shaders.enabled = true;
    assert!(m.pending.shader.is_none());
    m.choose_shader(None);
    assert_eq!(m.pending.shader.as_deref(), Some("horizon:ocean"));
    m.shaders.load(Vec::new(), "", "");
    assert_eq!(m.shaders.key(), Some(""));
}

#[test]
#[cfg(test)]
fn shader_preview_returns_without_applying() {
    let mut m = Menu::default();
    m.shaders.load(
        vec![
            ("a".into(), "A".into(), false),
            ("b".into(), "B".into(), true),
        ],
        "",
        "b",
    );
    assert_eq!(m.shaders.selected, Some(1));
    m.iris_key("f1");
    assert!(!m.shaders.hidden);
    m.shaders.in_world = true;
    m.iris_key("f1");
    assert!(m.shaders.hidden);
    m.iris_key("enter");
    m.iris_key("escape");
    assert!(!m.shaders.hidden && m.pending.go.is_none() && m.pending.shader.is_none());
    m.iris_key("space");
    m.iris_key("up");
    assert_eq!(m.shaders.key(), Some("a"));
    m.iris_key("escape");
    assert_eq!(m.pending.go, Some("back"));
    assert!(m.pending.shader.is_none());
}

#[test]
#[cfg(test)]
fn shader_drop_checks_format_and_never_overwrites() {
    let dir = std::env::temp_dir().join(format!("sodium-shader-{}", std::process::id()));
    std::fs::create_dir(&dir).unwrap();
    let dest = dir.join("shaderpacks");
    let src = dir.join("sample.hshader");
    std::fs::write(&src, b"example").unwrap();
    assert!(copy_shader(&dest, &src, |_| false).is_err());
    assert!(!dest.exists());
    assert_eq!(
        copy_shader(&dest, &src, |native| native).unwrap(),
        "sample.hshader"
    );
    std::fs::write(&src, b"new").unwrap();
    assert!(copy_shader(&dest, &src, |_| true).is_err());
    assert_eq!(
        std::fs::read(dest.join("sample.hshader")).unwrap(),
        b"example"
    );
    let z = dir.join("demo.zip");
    std::fs::rename(&src, &z).unwrap();
    assert_eq!(
        copy_shader(&dest, &z, |native| !native).unwrap(),
        "demo.zip"
    );
    assert!(copy_shader(&dest, &dir.join("demo.txt"), |_| true).is_err());
    for p in [dest.join("demo.zip"), dest.join("sample.hshader"), z] {
        std::fs::remove_file(p).unwrap();
    }
    std::fs::remove_dir(dest).unwrap();
    std::fs::remove_dir(dir).unwrap();
}
