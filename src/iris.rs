#[derive(Default)]
pub(super) struct Shaders {
    packs: Vec<(String, String, bool)>,
    selected: Option<usize>,
    current: String,
    enabled: bool,
}
impl Shaders {
    pub(super) fn load(&mut self, packs: Vec<(String, String, bool)>, current: &str, last: &str) {
        self.enabled = !current.is_empty();
        self.selected = packs
            .iter()
            .position(|p| p.0 == if self.enabled { current } else { last })
            .or_else(|| (!packs.is_empty()).then_some(0));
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
impl Menu {
    fn choose_shader(&mut self, dest: Option<&'static str>) {
        let Some(key) = self.shaders.key() else {
            return;
        };
        if key != self.shaders.current {
            self.pending.shader = Some(key.into());
            self.pending.refresh = true;
        }
        self.pending.go = dest;
    }
    fn iris(&mut self, d: &mut dyn DrawContext, p: Point, w: f32, h: f32) {
        shadow(d, "Shader Packs", Rect(0., 2., w, 20.), WHITE);
        shadow(
            d,
            if self.error.is_empty() {
                "Select"
            } else {
                &self.error
            },
            Rect(0., 15., w, 20.),
            GREY,
        );
        let cx = (w / 2.).floor();
        let width = 308f32.min(w - 50.);
        let left = cx - width / 2.;
        let view = Rect(0., 36., w, h - 94.);
        fill(d, view, 0x80000000);
        for y in [35., h - 58.] {
            fill(d, Rect(0., y, w, 1.), 0x66aaaaaa);
        }
        let count = self.shaders.packs.len();
        self.scroll[1].layout(view, 30. + count as f32 * 20.);
        let y = 40. - self.scroll[1].offset();
        if d.push_clip(view.data()).is_ok() {
            let toggle = Rect(left, y, width - 22., 20.);
            let enabled = self.shaders.enabled;
            frame(d, toggle, toggle.contains(p), count > 0 || enabled);
            shadow(
                d,
                if enabled {
                    "Shaders: Enabled"
                } else {
                    "Shaders: Disabled"
                },
                toggle,
                if count > 0 || enabled { WHITE } else { GREY },
            );
            if count > 0 || enabled {
                self.add(toggle.intersect(view), Action::Shaders);
            }
            let refresh = Rect(left + width - 20., y, 20., 20.);
            frame(d, refresh, refresh.contains(p), true);
            shadow(d, "↻", refresh, WHITE);
            self.add(refresh.intersect(view), Action::Reload);
            if count == 0 {
                shadow(
                    d,
                    "No shader packs found",
                    Rect(left, y + 28., width, 20.),
                    GREY,
                );
            }
            for i in 0..count {
                let b = Rect(left, y + 22. + i as f32 * 20., width, 18.);
                if b.bottom() <= view.1 || b.1 >= view.bottom() {
                    continue;
                }
                let (key, name, _) = &self.shaders.packs[i];
                let selected = Some(i) == self.shaders.selected;
                if selected && enabled {
                    fill(d, b, 0x99000000);
                    border(d, b, WHITE);
                }
                if b.contains(p) {
                    fill(d, b, 0x40ffffff);
                }
                let name = crop(d, name, width - 10.);
                shadow(
                    d,
                    &name,
                    b,
                    if !enabled {
                        GREY
                    } else if key == &self.shaders.current {
                        0xffffee66
                    } else {
                        WHITE
                    },
                );
                self.add(b.intersect(view), Action::Pack(i));
            }
            let _ = d.pop_clip();
        }
        self.list_bar(d, 1);
        let settings = self.shaders.enabled
            && self
                .shaders
                .selected
                .is_some_and(|i| self.shaders.packs[i].2);
        let dirty = self
            .shaders
            .key()
            .is_some_and(|k| k != self.shaders.current);
        self.vanilla(
            d,
            p,
            Rect(cx - 154., h - 51., 152., 20.),
            "Open Shader Pack Folder...",
            Action::Go("shader_folder"),
            true,
        );
        self.vanilla(
            d,
            p,
            Rect(cx + 2., h - 51., 152., 20.),
            "Shader Pack Settings...",
            Action::PickPack(Some("shader_settings")),
            settings,
        );
        self.vanilla(
            d,
            p,
            Rect(cx - 154., h - 27., 100., 20.),
            "Cancel",
            Action::Done,
            true,
        );
        self.vanilla(
            d,
            p,
            Rect(cx - 50., h - 27., 100., 20.),
            "Apply",
            Action::PickPack(None),
            dirty,
        );
        self.vanilla(
            d,
            p,
            Rect(cx + 54., h - 27., 100., 20.),
            "Done",
            Action::PickPack(Some("back")),
            true,
        );
        if cx > 200. {
            d.text("Iris", [2., h - 10.], WHITE, true);
        }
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
