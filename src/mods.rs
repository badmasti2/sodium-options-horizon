impl Menu {
    fn mods(&mut self, d: &mut dyn DrawContext, p: Point, w: f32, h: f32) {
        let pane = (w / 2.).floor() - 8.;
        let right = w - pane;
        let bottom = h - 34.;
        shadow(d, "Mods", Rect(0., 2., pane, 20.), WHITE);
        let search = Rect(16., 22., pane - 54., 20.);
        self.search_box(d, p, search, "");
        border(d, search, WHITE);
        let filter = Rect(pane - 35., 22., 20., 20.);
        self.vanilla(d, p, filter, "", Action::Filter, true);
        symbol(d, filter, "filters", filter.contains(p));
        let categories = ["All mods", "Installed files", "Video integrations"];
        for (i, label) in ["Add native mods through", "Horizon Launcher"]
            .iter()
            .enumerate()
        {
            shadow(d, label, Rect(right, 8. + 11. * i as f32, pane, 20.), GREY);
        }
        let q = self.query.to_lowercase();
        let mut items = Vec::new();
        if self.mod_filter != 1 {
            for (g, info) in GROUPS.iter().enumerate() {
                let name = if g == crate::catalog::SKIN {
                    "3d-Skin-Layers"
                } else {
                    info.name
                };
                if name.to_lowercase().contains(&q)
                    || info.sprite.contains(&q)
                    || info.name.to_lowercase().contains(&q)
                {
                    items.push((g, name.to_string(), info.sprite.to_string(), true));
                }
            }
        }
        if self.mod_filter != 2 {
            for (i, m) in self.installed.iter().enumerate() {
                if m.name.to_lowercase().contains(&q) || m.id.to_lowercase().contains(&q) {
                    items.push((GROUPS.len() + i, m.name.clone(), m.id.clone(), m.enabled));
                }
            }
        }
        items.sort_by_cached_key(|a| a.1.to_lowercase());
        if !items.iter().any(|a| a.0 == self.picked) {
            self.picked = items.first().map_or(usize::MAX, |a| a.0);
        }
        let count = format!(
            "Showing {} mod{}",
            items.len(),
            if items.len() == 1 { "" } else { "s" }
        );
        d.text(&count, [16., 52.], WHITE, true);
        let compact = self.on("m.compact");
        let row = if compact { 22. } else { 36. };
        let list = Rect(0., 65., pane, bottom - 65.);
        self.scroll[0].layout(list, row * items.len() as f32 + 8.);
        let first = 69. - self.scroll[0].offset();
        for view in [list, Rect(right, 106., pane, bottom - 106.)] {
            fill(d, view, 0x70000000);
            for y in [view.1, view.bottom() - 1.] {
                fill(d, Rect(view.0, y, pane, 1.), 0x66aaaaaa);
            }
        }
        if d.push_clip(list.data()).is_ok() {
            for (i, (n, name, _, on)) in items.iter().enumerate() {
                let y = first + i as f32 * row;
                let b = Rect(4., y, pane - 14., row);
                if b.bottom() <= list.1 || b.1 >= bottom {
                    continue;
                }
                self.add(b.intersect(list), Action::Select(*n));
                if *n == self.picked {
                    fill(d, b, 0xff000000);
                    border(d, b, if self.focus { WHITE } else { 0xff808080 });
                } else if b.contains(p) {
                    fill(d, b, 0x30ffffff);
                }
                let sz = row - 4.;
                if *n < GROUPS.len() {
                    self.icon(d, *n, 6., y + 2., sz, WHITE);
                } else {
                    shadow(
                        d,
                        name.get(..1).unwrap_or("?"),
                        Rect(6., y + 2., sz, sz),
                        ACCENT,
                    );
                }
                let tx = 8. + sz;
                let badge = if !on {
                    "Disabled"
                } else if *n == crate::catalog::SKIN || *n == DH {
                    ""
                } else if *n >= GROUPS.len() {
                    "Installed"
                } else {
                    "Client"
                };
                let bw = if badge.is_empty() {
                    0.
                } else {
                    d.text_width(badge) + 7.
                };
                let title = crop(d, name, b.right() - tx - bw - 4.);
                d.text(&title, [tx, y + 3.], WHITE, true);
                if bw > 0. {
                    let bx = tx + d.text_width(&title) + 3.;
                    fill(d, Rect(bx, y + 1., bw, 11.), 0xff12284a);
                    border(d, Rect(bx, y + 1., bw, 11.), 0xff2a4a78);
                    d.text(badge, [bx + 3., y + 3.], 0xffced9ea, false);
                }
                let desc = if *n < GROUPS.len() {
                    GROUPS[*n].description
                } else {
                    self.installed[*n - GROUPS.len()].detail.as_str()
                };
                for (j, l) in line_wrap(d, desc, b.right() - tx - 7.)
                    .iter()
                    .take(if compact { 1 } else { 2 })
                    .enumerate()
                {
                    let text = crop(d, l, b.right() - tx - 7.);
                    d.text(&text, [tx + 4., y + 13. + j as f32 * 9.], 0xff808080, true);
                }
            }
            let _ = d.pop_clip();
        }
        self.list_bar(d, 0);
        if let Some((n, name, id, on)) = items.iter().find(|a| a.0 == self.picked) {
            let [author, license, website, issues, source, discord] = crate::metadata::details(id);
            let mut config = true;
            let detail;
            let desc;
            if *n < GROUPS.len() {
                desc = GROUPS[*n].description;
                self.icon(d, *n, right, 48., 32., WHITE);
            } else {
                let entry = &self.installed[*n - GROUPS.len()];
                detail = entry.detail.clone();
                desc = detail.as_str();
                config = entry.config;
                shadow(
                    d,
                    name.get(..1).unwrap_or("?"),
                    Rect(right, 48., 32., 32.),
                    ACCENT,
                );
            }
            for (j, text) in [
                name.as_str(),
                if *n < GROUPS.len() {
                    "Horizon integration"
                } else if *on {
                    "Enabled"
                } else {
                    "Installed"
                },
                &if author.is_empty() {
                    id.clone()
                } else {
                    format!("By {author}")
                },
            ]
            .iter()
            .enumerate()
            {
                let text = crop(d, text, pane - 62.);
                d.text(
                    &text,
                    [right + 36., 49. + 10.5 * j as f32],
                    if j == 0 { WHITE } else { GREY },
                    true,
                );
            }
            let settings = Rect(w - 24., 48., 20., 20.);
            self.vanilla(d, p, settings, "", Action::Configure(*n), config);
            symbol(d, settings, "configure", config && settings.contains(p));
            for (i, (label, url)) in [("Website", website), ("Issues", issues)]
                .into_iter()
                .enumerate()
            {
                let width = (pane - 4.) / 2.;
                self.vanilla(
                    d,
                    p,
                    Rect(right + (width + 4.) * i as f32, 84., width, 20.),
                    label,
                    Action::Link(url),
                    !url.is_empty(),
                );
            }
            let detail_area = Rect(right, 107., pane, bottom - 108.);
            let mut lines = Vec::new();
            for line in line_wrap(d, desc, pane - 16.) {
                lines.push((0., line, ""));
            }
            if !source.is_empty() || !discord.is_empty() {
                lines.extend([(0., String::new(), ""), (0., "Links:".into(), "")]);
                for (text, url) in [("Source", source), ("Discord", discord)] {
                    if !url.is_empty() {
                        lines.push((8., text.into(), url));
                    }
                }
            }
            for (label, text) in [("License:", license), ("Credits:", author)] {
                if text.is_empty() {
                    continue;
                }
                lines.extend([(0., String::new(), ""), (0., label.into(), "")]);
                if label == "Credits:" {
                    lines.push((8., "Authors:".into(), ""));
                }
                let indent = if label == "Credits:" { 16. } else { 8. };
                for l in line_wrap(d, text, pane - 16. - indent) {
                    lines.push((indent, l, ""));
                }
            }
            self.scroll[1].layout(detail_area, lines.len() as f32 * 10. + 10.);
            if d.push_clip(detail_area.data()).is_ok() {
                for (j, (indent, line, url)) in lines.into_iter().enumerate() {
                    let x = right + 5. + indent;
                    let y = 112. + 10. * j as f32 - self.scroll[1].offset();
                    let color = if url.is_empty() { GREY } else { 0xff5555ff };
                    d.text(&line, [x, y], color, true);
                    if !url.is_empty() {
                        let len = d.text_width(&line);
                        fill(d, Rect(x, y + 8., len, 1.), color);
                        self.add(
                            Rect(x, y, len, 10.).intersect(detail_area),
                            Action::Link(url),
                        );
                    }
                }
                let _ = d.pop_clip();
            }
            self.list_bar(d, 1);
        }
        let width = ((w - 8.) / 2.).min(150.);
        self.vanilla(
            d,
            p,
            Rect(w / 2. - 4. - width, h - 28., width, 20.),
            "Open Mods Folder",
            Action::Folder,
            true,
        );
        self.vanilla(
            d,
            p,
            Rect(w / 2. + 4., h - 28., width, 20.),
            "Done",
            Action::Done,
            true,
        );
        if filter.contains(p) {
            let _ = d.gui_tooltip(
                &[
                    mod_api::Text::literal(categories[self.mod_filter as usize]),
                    mod_api::Text::literal("Click to cycle filters"),
                    mod_api::Text::literal("Right click to manage mods in Horizon"),
                ],
                p,
            );
        }
        if !self.error.is_empty() {
            d.text(&self.error, [6., h - 12.], 0xffff5555, true);
        }
    }
    fn list_bar(&mut self, d: &mut dyn DrawContext, i: usize) {
        let scroll = self.scroll[i];
        if scroll.limit() <= 0. {
            return;
        }
        let t = scroll.track();
        let thumb = scroll.thumb();
        fill(d, Rect(t.right() - 5., t.1, 6., t.3), 0xff000000);
        fill(d, Rect(t.right() - 5., thumb.1, 6., thumb.3), 0xffbdbdbd);
        self.add(Rect(t.right() - 6., t.1, 7., t.3), Action::Track(i));
    }
}
