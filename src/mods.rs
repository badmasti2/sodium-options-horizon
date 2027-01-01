impl Menu {
    pub(super) fn recovery_button(&mut self, d: &mut dyn DrawContext, p: Point) {
        // Horizon reserves 304px in the center for the two footer buttons.
        let [w, h] = d.size();
        let rect = if w >= 480. {
            Rect(4., h - 27., 80., 20.)
        } else {
            Rect((w * 0.5 - 40.).floor(), h - 37., 80., 10.)
        };
        self.recovery = Some(rect);
        if rect.3 == 20. {
            frame(d, rect, rect.contains(p), true);
        }
        shadow(
            d,
            "Integrations",
            rect,
            if rect.contains(p) { ACCENT } else { WHITE },
        );
    }
    fn mod_switch(&mut self, d: &mut dyn DrawContext, p: Point, group: usize, b: Rect, clip: Rect) {
        let on = self.on(GROUPS[group].switch);
        let hit = b.intersect(clip);
        if hit.2 <= 0. || hit.3 <= 0. {
            return;
        }
        self.add(hit, Action::Toggle(group));
        let track = Rect(b.0 + 2., b.1 + ((b.3 - 12.) / 2.).floor(), 24., 12.);
        fill(d, track, if on { 0xff12674f } else { 0xff353535 });
        border(
            d,
            track,
            if hit.contains(p) {
                WHITE
            } else if on {
                ACCENT
            } else {
                GREY
            },
        );
        let x = track.0 + if on { 14. } else { 2. };
        fill(
            d,
            Rect(x, track.1 + 2., 8., 8.),
            if on { ACCENT } else { WHITE },
        );
    }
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
        let categories = [
            "All mods",
            "Installed files",
            "Integrations",
            "Enabled",
            "Disabled",
        ];
        for (i, label) in ["Toggle a built-in mod or", "use its gear to configure"]
            .iter()
            .enumerate()
        {
            shadow(d, label, Rect(right, 8. + 11. * i as f32, pane, 20.), GREY);
        }
        let q = self.query.to_lowercase();
        let descriptions = self.on("m.mod_search_desc") && !q.is_empty();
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
                    || (descriptions && info.description.to_lowercase().contains(&q))
                {
                    items.push((
                        g,
                        name.to_string(),
                        info.sprite.to_string(),
                        self.on(info.switch),
                    ));
                }
            }
        }
        if self.mod_filter != 2 {
            for (i, m) in self.installed.iter().enumerate() {
                if m.name.to_lowercase().contains(&q)
                    || m.id.to_lowercase().contains(&q)
                    || (descriptions && m.detail.to_lowercase().contains(&q))
                {
                    items.push((GROUPS.len() + i, m.name.clone(), m.id.clone(), m.enabled));
                }
            }
        }
        items.sort_by_cached_key(|a| a.1.to_lowercase());
        match self.mod_filter {
            3 => items.retain(|a| a.3),
            4 => items.retain(|a| !a.3),
            _ => (),
        }
        match self.get("m.mod_sort") {
            "1" => items.reverse(),
            "2" => items.sort_by_key(|a| !a.3),
            "3" => items.sort_by_key(|a| a.3),
            _ => (),
        }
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
                let end = if *n < GROUPS.len() {
                    self.mod_switch(d, p, *n, Rect(b.right() - 30., y, 28., row), list);
                    b.right() - 30.
                } else {
                    b.right()
                };
                if self.on("m.mod_icons") {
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
                }
                let tx = 8. + if self.on("m.mod_icons") { sz } else { 0. };
                let badge = if !on {
                    "Disabled"
                } else if !self.on("m.mod_badges") || *n == crate::catalog::SKIN || *n == DH {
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
                let title = crop(d, name, end - tx - bw - 4.);
                d.text(&title, [tx, y + 3.], if *on { WHITE } else { GREY }, true);
                if bw > 0. {
                    let bx = tx + d.text_width(&title) + 3.;
                    fill(d, Rect(bx, y + 1., bw, 11.), 0xff12284a);
                    border(d, Rect(bx, y + 1., bw, 11.), 0xff2a4a78);
                    d.text(badge, [bx + 3., y + 3.], 0xffced9ea, false);
                }
                if !self.on("m.mod_desc") {
                    continue;
                }
                let desc = if *n < GROUPS.len() {
                    GROUPS[*n].description
                } else {
                    self.installed[*n - GROUPS.len()].detail.as_str()
                };
                for (j, l) in line_wrap(d, desc, end - tx - 7.)
                    .iter()
                    .take(if compact { 1 } else { 2 })
                    .enumerate()
                {
                    let text = crop(d, l, end - tx - 7.);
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
                    if *on { "Enabled" } else { "Disabled" }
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
                let text = crop(d, text, pane - if *n < GROUPS.len() { 94. } else { 62. });
                d.text(
                    &text,
                    [right + 36., 49. + 10.5 * j as f32],
                    if j == 0 { WHITE } else { GREY },
                    true,
                );
            }
            let settings = Rect(w - 24., 48., 20., 20.);
            if *n < GROUPS.len() {
                let b = Rect(w - 56., 48., 28., 20.);
                self.mod_switch(d, p, *n, b, b);
            }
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
            let note = match GROUPS.get(*n).map(|g| g.switch) {
                Some("m.continuity" | "m.fusion" | "m.animatica" | "m.emf" | "m.etf") => {
                    "Horizon reloads packs when you apply changes."
                }
                Some("grass") => "Applying block and layer changes reloads packs.",
                Some("m.xaero_minimap") => "Y opens detailed map settings. Rebind map keys in Controls.",
                Some("m.world_map") => "M opens the map. B creates a waypoint. U opens the list.",
                Some("m.world_animations") => "Speed is per block type. 100% is half a second.",
                Some("m.mod_menu") => {
                    "When disabled, use Integrations in Horizon's Mods screen to turn this back on."
                }
                Some("m.world_trash") => "When off, Horizon deletes worlds permanently.",
                Some("m.sodium") => {
                    "When off, Video Settings uses Horizon’s menu. Your graphics settings stay the same."
                }
                Some("m.iris") => {
                    "When off, use Horizon’s shader picker. Your selected pack stays installed."
                }
                Some("m.better_f3") => {
                    "Switch off for Horizon’s debug screen. Use the gear to edit either column."
                }
                Some("m.more_culling") => {
                    "Switch off for Horizon’s default cave visibility. Native graphics preferences stay in effect."
                }
                Some("m.simple_packs" | "m.soul_fire") => {
                    "Reopen a world to refresh its data packs."
                }
                None => "Manage installed files through Horizon Launcher.",
                _ => "",
            };
            if !note.is_empty() {
                for line in line_wrap(d, note, pane - 16.) {
                    lines.push((0., line, ""));
                }
                lines.push((0., String::new(), ""));
            }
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
