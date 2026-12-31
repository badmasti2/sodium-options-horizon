fn shadow(d: &mut dyn DrawContext, text: &str, r: Rect, color: u32) {
    // Java rounds the half-width before subtracting it from the center.
    let x = (r.0 + r.2 * 0.5).floor() - (d.text_width(text) * 0.5).floor();
    d.text(text, [x, r.1 + ((r.3 - 8.) * 0.5).floor()], color, true);
}
fn frame(d: &mut dyn DrawContext, r: Rect, hover: bool, active: bool) {
    let sprite = if !active {
        "gui/sprites/widget/button_disabled"
    } else if hover {
        "gui/sprites/widget/button_highlighted"
    } else {
        "gui/sprites/widget/button"
    };
    d.gui_nine_slice(sprite, r.data(), WHITE);
}
fn symbol(d: &mut dyn DrawContext, r: Rect, id: &str, hover: bool) {
    let name = format!(
        "sodium_options:{id}-{}",
        if hover { "focused" } else { "enabled" }
    );
    d.sprite(&name, [0., 0., 20., 20.], r.data(), None);
}
impl Menu {
    fn vanilla(
        &mut self,
        d: &mut dyn DrawContext,
        p: Point,
        b: Rect,
        label: &str,
        action: Action,
        enabled: bool,
    ) {
        frame(d, b, b.contains(p), enabled);
        if !label.is_empty() {
            let text = crop(d, label, b.2 - 6.);
            shadow(d, &text, b, if enabled { WHITE } else { GREY });
        }
        if enabled {
            self.add(b, action);
        }
    }
    pub(super) fn pause_icon(&self, d: &mut dyn DrawContext, p: Point) {
        if let Some([x, y, w, h]) = self.pause_button {
            let b = Rect(x, y, w, h);
            symbol(d, b, "mods", b.contains(p));
            if b.contains(p) {
                let _ = d.gui_tooltip(&[mod_api::Text::literal("Mods")], p);
            }
        }
    }
    pub(super) fn title_buttons(&mut self, d: &mut dyn DrawContext, p: Point) {
        self.title_hits.clear();
        let Some((y, friends)) = self.title_row else {
            return;
        };
        let cx = (d.size()[0] * 0.5).floor();
        let mut tip = None;
        for (i, (id, label, icon)) in [
            ("friends", "Friends", "minecraft:friends/friends"),
            ("language", "Language", "minecraft:icon/language"),
            (
                "accessibility",
                "Accessibility Settings",
                "minecraft:icon/accessibility",
            ),
            ("mods", "Mods", ""),
            ("options", "Options...", ""),
            ("quit", "Quit Game", ""),
        ]
        .into_iter()
        .enumerate()
        {
            let b = if i < 4 {
                Rect(cx - 46. + i as f32 * 24., y, 20., 20.)
            } else {
                Rect(cx - 100. + (i - 4) as f32 * 102., y + 24., 98., 20.)
            };
            let enabled = i != 0 || friends;
            let over = b.contains(p);
            frame(d, b, over, enabled);
            if i < 4 {
                if i == 3 {
                    symbol(d, b, "mods", over);
                } else {
                    d.sprite(
                        icon,
                        [0., 0., 15., 15.],
                        [b.0 + 2., b.1 + 2., 15., 15.],
                        None,
                    );
                }
                if over {
                    tip = Some(label);
                }
            } else {
                shadow(d, label, b, WHITE);
            }
            if enabled {
                self.title_hits.push((b, id));
            }
        }
        if let Some(t) = tip {
            let _ = d.gui_tooltip(&[mod_api::Text::literal(t)], p);
        }
    }
    pub(super) fn title_press(&mut self, p: Point) -> bool {
        if self.title_row.is_none() {
            return false;
        }
        self.title_click = self
            .title_hits
            .iter()
            .find(|(b, _)| b.contains(p))
            .map(|(_, id)| *id);
        self.title_click.is_some()
    }
    fn options(&mut self, d: &mut dyn DrawContext, p: Point, w: f32, h: f32) {
        let cx = (w / 2.).floor();
        let y = 29.;
        shadow(d, "Options", Rect(0., 6., w, 20.), WHITE);
        let fov = Rect(cx - 154., y, 150., 20.);
        frame(d, fov, false, false);
        let value = (self.get("v.fov").parse::<f32>().unwrap_or(0.) * 40. + 70.)
            .round()
            .clamp(30., 110.);
        let slider = Rect(fov.0 + ((value - 30.) * 142. / 80.).round(), y, 8., 20.);
        frame(d, slider, fov.contains(p), true);
        shadow(
            d,
            &match value as i32 {
                110 => "FOV: Quake Pro".into(),
                70 => "FOV: Normal".into(),
                _ => format!("FOV: {value}"),
            },
            fov,
            WHITE,
        );
        self.add(fov, Action::Fov);
        self.vanilla(
            d,
            p,
            Rect(cx + 4., y, 150., 20.),
            "Online...",
            Action::Go("online"),
            true,
        );
        let dh = if cx >= 180. {
            Rect(cx - 180., y, 20., 20.)
        } else {
            Rect(4., 4., 20., 20.)
        };
        self.vanilla(d, p, dh, "", Action::Distant, true);
        d.sprite(
            "sodium_options:dh-button",
            [0., if dh.contains(p) { 20. } else { 0. }, 20., 20.],
            dh.data(),
            None,
        );
        if dh.contains(p) {
            let _ = d.gui_tooltip(&[mod_api::Text::literal("Distant Horizons")], p);
        }
        let base = 91f32.min(h - 153.).max(50.);
        for (i, (caption, dest)) in [
            ("Skin Customization...", "skin"),
            ("Music & Sounds...", "sound"),
            ("Video Settings...", "video"),
            ("Controls...", "controls"),
            ("Language...", "language"),
            ("Chat Settings...", "chat"),
            ("Resource Packs...", "packs"),
            ("Accessibility Settings...", "accessibility"),
            ("Telemetry Data...", ""),
            ("Credits & Attribution...", "credits"),
        ]
        .into_iter()
        .enumerate()
        {
            self.vanilla(
                d,
                p,
                Rect(
                    cx - 154. + 158. * (i % 2) as f32,
                    base + 24. * (i / 2) as f32,
                    150.,
                    20.,
                ),
                caption,
                Action::Go(dest),
                !dest.is_empty(),
            );
        }
        self.vanilla(
            d,
            p,
            Rect(cx - 100., h - 27., 200., 20.),
            "Done",
            Action::Done,
            true,
        );
    }
    pub(super) fn typed(&mut self, c: char) {
        if self.in_debug_menu() {
            if matches!(self.debug_ui.page, DebugPage::Color(_)) && c.is_ascii_hexdigit() {
                if self.debug_ui.hex.len() == 6 {
                    self.debug_ui.hex.clear();
                }
                self.debug_ui.hex.push(c.to_ascii_uppercase());
            }
            return;
        }
        if self.is_lod() {
            if let Some(text) = &mut self.radius
                && c.is_ascii_digit()
                && text.len() < 7
            {
                text.push(c);
            }
        } else if matches!(self.page, "video" | "mods") {
            if c.is_control() || (c == ' ' && !self.focus) || self.query.len() >= 256 {
                return;
            }
            self.query.push(c);
            self.filter();
        }
    }
}

#[test]
fn live_fov_uses_degrees() {
    let mut m = Menu::default();
    for (x, expected) in [(4., "30"), (75., "70"), (146., "110")] {
        m.drag = Some(Drag::Fov(Rect(0., 0., 150., 20.)));
        m.release([x, 10.]);
        assert_eq!(m.pending.edits.pop().unwrap().1, expected);
    }
}

impl Menu {
    fn reset_ready(&self) -> bool {
        self.reset_since.is_some_and(|t| {
            t.elapsed().as_millis() >= crate::features::number("reset_delay") as u128
        })
    }
    fn confirm_reset(&mut self, d: &mut dyn DrawContext, p: Point, w: f32, h: f32) {
        let x = (w * 0.5).floor();
        let y = (h * 0.5).floor() - 34.;
        shadow(
            d,
            "Are you sure you want to reset your keys?",
            Rect(0., y, w, 10.),
            WHITE,
        );
        shadow(
            d,
            "This action cannot be undone.",
            Rect(0., y + 17., w, 10.),
            WHITE,
        );
        let width = (x - 8.).clamp(1., 150.);
        for (confirm, label, action, left) in [
            (true, "Continue", "reset_all", x - 4. - width),
            (false, "Cancel", "cancel_reset", x + 4.),
        ] {
            let active = !confirm || self.reset_ready();
            let left = if crate::features::enabled("reset_flip") {
                2. * x - left - width
            } else {
                left
            };
            let rect = Rect(left, y + 52., width, 20.);
            frame(
                d,
                rect,
                rect.contains(p) || self.reset_focus == Some(confirm),
                active,
            );
            let color = if !active {
                GREY
            } else if confirm && crate::features::enabled("reset_warning") {
                0xffff5555
            } else {
                WHITE
            };
            shadow(d, label, rect, color);
            if active {
                self.add(rect, Action::Go(action));
            }
        }
    }

    fn reset_key(&mut self, key: &str) {
        if self.pending.go.is_some() {
            return;
        }
        let confirm = match key {
            "escape" => false,
            "left" => {
                self.reset_focus = Some(!crate::features::enabled("reset_flip"));
                return;
            }
            "right" => {
                self.reset_focus = Some(crate::features::enabled("reset_flip"));
                return;
            }
            "tab" => {
                self.reset_focus = Some(!self.reset_focus.unwrap_or(true));
                return;
            }
            "enter" | "keypad.enter" | "space" => {
                // Holding the key that opened the dialog cannot confirm it.
                let Some(choice) = self.reset_focus else {
                    return;
                };
                choice
            }
            _ => return,
        };
        if confirm && (!crate::features::enabled("reset_keyboard") || !self.reset_ready()) {
            return;
        }
        self.pending.go = Some(if confirm { "reset_all" } else { "cancel_reset" });
        self.pending.click = key != "escape";
    }
}
