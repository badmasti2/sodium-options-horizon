impl Menu {
    fn is_lod(&self) -> bool {
        self.page == "video" && self.group == DH && self.from_mods
    }
    fn finish_radius(&mut self) -> bool {
        let Some(raw) = &self.radius else { return true };
        match raw.parse::<u32>() {
            Ok(n) if n <= 1 << 22 => {
                self.radius = None;
                self.put("g.lodDistance", n.to_string());
                true
            }
            _ => {
                self.error = "Enter a radius from 0 to 4194304 chunks".into();
                false
            }
        }
    }
    fn leave_lod(&mut self, host: &dyn ClientHost, save: bool) {
        if self.advanced && !save {
            self.advanced = false;
            self.scroll[1].pos = 0.;
            return;
        }
        if save {
            if !self.finish_radius() {
                return;
            }
            self.apply(host);
        } else {
            self.edits.clear();
        }
        self.pending.go = Some("back");
    }
    fn lod_change(&mut self, i: usize, reset: bool, right: bool) {
        let rows = GROUPS[DH].tabs[0].1;
        if reset {
            let (key, val) = match i {
                0 | 1 => {
                    self.radius = None;
                    self.saved_lod = None;
                    ("g.lodDistance", "0")
                }
                2 => ("g.farDetail", "full"),
                3 => ("g.workers", "0"),
                6 => ("v.renderClouds", "true"),
                7 => ("g.lodDiskCacheMiB", "512"),
                8 => ("x.lodZoomDetail", "true"),
                9..=12 => (rows[i - 4].key, "0"),
                _ => return,
            };
            self.put(key, val.into());
            return;
        }
        match i {
            0 | 2 => self.change(rows[i], right),
            1 => {
                self.radius = Some(String::new());
                self.error.clear();
            }
            3 => {
                let cpus = std::thread::available_parallelism().map_or(4, usize::from);
                let choices = [
                    1,
                    (cpus / 4).max(1),
                    0,
                    (cpus * 3 / 4).clamp(1, 64),
                    cpus.min(64),
                ];
                let current = self.get("g.workers").parse::<usize>().unwrap_or(0);
                let mut k = choices.iter().position(|&n| n == current).unwrap_or(2);
                for _ in 0..5 {
                    k = (k + if right { 4 } else { 1 }) % 5;
                    if choices[k] != current {
                        break;
                    }
                }
                self.put("g.workers", choices[k].to_string());
            }
            6 => {
                let next = if self.get("v.renderClouds") == "false" {
                    self.saved_clouds.clone().unwrap_or_else(|| "true".into())
                } else {
                    self.saved_clouds = Some(self.get("v.renderClouds").into());
                    "false".into()
                };
                self.put("v.renderClouds", next);
            }
            7..=12 => self.change(rows[i - 4], right),
            _ => {}
        }
    }
    fn lod(&mut self, d: &mut dyn DrawContext, p: Point, w: f32, h: f32) {
        let header = if self.advanced {
            "Advanced options"
        } else {
            "Distant Horizons config"
        };
        shadow(d, header, Rect(0., 9., w, 20.), WHITE);
        let view = Rect(0., 31., w, h - 62.);
        fill(d, view, 0x66000000);
        for y in [30., h - 31.] {
            fill(d, Rect(0., y, w, 1.), 0x66aaaaaa);
        }
        self.scroll[1].layout(view, if self.advanced { 154. } else { 202. });
        let top = 34. - self.scroll[1].offset();
        let width = (w * 0.34).min(150.);
        let vx = w - 75. - width;
        let mut hint = None;
        if d.push_clip(view.data()).is_ok() {
            let rows = GROUPS[DH].tabs[0].1;
            for (j, i) in (if self.advanced { 7..13 } else { 0..7 }).enumerate() {
                let y = top + 25. * j as f32;
                let (label, val) = match i {
                    0 => (
                        rows[0].name,
                        if self.on("lod") { "True" } else { "False" }.to_owned(),
                    ),
                    1 => (
                        rows[1].name,
                        self.radius
                            .clone()
                            .unwrap_or_else(|| self.get(rows[1].key).into()),
                    ),
                    2 => (
                        rows[2].name,
                        if self.get("g.farDetail") == "full" {
                            "Full"
                        } else {
                            "Reduced"
                        }
                        .to_owned(),
                    ),
                    3 => (
                        "CPU Load",
                        match self.get("g.workers") {
                            "0" => "3. Balanced".into(),
                            "1" => "1. Minimal".into(),
                            s => format!("{s} workers"),
                        },
                    ),
                    4 => ("Distant Generator Plan", "Horizon".into()),
                    5 => ("Show Generation Progress", "Disabled".into()),
                    6 => (
                        "Enable Cloud Rendering",
                        if self.get("v.renderClouds") == "false" {
                            "False"
                        } else {
                            "True"
                        }
                        .into(),
                    ),
                    7 => (
                        rows[3].name,
                        match self.get(rows[3].key) {
                            "0" => "Off".into(),
                            "unlimited" => "Unlimited".into(),
                            n => format!("{n} MiB"),
                        },
                    ),
                    9..=12 => (rows[i - 4].name, self.display(rows[i - 4])),
                    _ => (
                        rows[4].name,
                        if self.on(rows[4].key) {
                            "True"
                        } else {
                            "False"
                        }
                        .into(),
                    ),
                };
                let text = crop(d, label, vx - 12.);
                d.text(&text, [vx - 9. - d.text_width(&text), y + 5.], WHITE, true);
                let field = Rect(vx, y, width, 20.);
                let active = !matches!(i, 4 | 5);
                if i == 1 {
                    let b = Rect(vx, y, width - 4., 20.);
                    fill(d, b, 0xff000000);
                    border(d, b, if self.radius.is_some() { WHITE } else { GREY });
                    d.text(&val, [vx + 4., y + 6.], WHITE, true);
                    if self.radius.is_some() {
                        let caret = vx + 4. + d.text_width(&val);
                        fill(d, Rect(caret, y + 5., 1., 10.), WHITE);
                    }
                } else {
                    frame(d, field, field.contains(p), active);
                    let color = match val.as_str() {
                        "True" => 0xff55ff55,
                        "False" => 0xffff5555,
                        _ if !active => GREY,
                        _ => WHITE,
                    };
                    shadow(d, &val, field, color);
                }
                let reset = Rect(w - 70., y, 60., 20.);
                frame(d, reset, reset.contains(p), active);
                shadow(d, "Reset", reset, if active { 0xffff5555 } else { GREY });
                if active {
                    self.add(field.intersect(view), Action::Lod(i, false));
                    self.add(reset.intersect(view), Action::Lod(i, true));
                }
                if field.contains(p) {
                    hint = match i {
                        3 => Some("Shares Horizon's chunk worker count. Balanced uses Auto."),
                        4 | 5 => Some("Horizon does not expose this setting."),
                        6 => Some("Uses Horizon's global cloud setting."),
                        _ => None,
                    };
                }
            }
            if !self.advanced {
                let b = Rect(w - 210., top + 175., 200., 20.);
                frame(d, b, b.contains(p), true);
                shadow(d, "Advanced options", b, WHITE);
                self.add(b.intersect(view), Action::Advanced);
            }
            let _ = d.pop_clip();
        }
        self.vanilla(
            d,
            p,
            Rect(w / 2. - 154., h - 28., 150., 20.),
            "Back",
            Action::LodDone(false),
            true,
        );
        self.vanilla(
            d,
            p,
            Rect(w / 2. + 4., h - 28., 150., 20.),
            "Done",
            Action::LodDone(true),
            true,
        );
        if let Some(t) = hint {
            let _ = d.gui_tooltip(&[mod_api::Text::literal(t)], p);
        }
        if !self.error.is_empty() {
            d.text(&self.error, [6., h - 44.], 0xffff5555, true);
        }
    }
}
#[cfg(test)]
#[test]
fn lod_radius_rejects_invalid_input_and_restores() {
    let mut m = Menu::default();
    m.radius = Some("4194305".into());
    assert!(!m.finish_radius());
    m.radius = Some("256".into());
    assert!(m.finish_radius());
    m.lod_change(0, false, false);
    assert!(!m.on("lod"));
    m.lod_change(0, false, false);
    assert_eq!(m.get("g.lodDistance"), "256");
}
