use crate::swap_curve as curve;

struct CurveEditor {
    points: Vec<Point>,
    slot: usize,
    preview: Option<(usize, Instant)>,
    item: Option<mod_api::ItemKey>,
}

impl CurveEditor {
    fn point(grid: Rect, [x, y]: Point) -> Point {
        [
            (grid.0 + x * grid.2).round(),
            (grid.bottom() - y * grid.3).round(),
        ]
    }

    fn nearest(&self, grid: Rect, mouse: Point) -> Option<usize> {
        self.points.iter().position(|&point| {
            let [x, y] = Self::point(grid, point);
            (x - mouse[0]).abs() <= 3. && (y - mouse[1]).abs() <= 3.
        })
    }

    fn drag(&mut self, grid: Rect, i: usize, p: Point) {
        if i >= self.points.len() || !p.iter().all(|v| v.is_finite()) {
            return;
        }
        let x = ((p[0] - grid.0) / grid.2).clamp(0.01, 0.99);
        let y = ((grid.bottom() - p[1]) / grid.3).clamp(-0.16, 1.16);
        let left = if i == 0 { 0. } else { self.points[i - 1][0] };
        let right = self.points.get(i + 1).map_or(1., |p| p[0]);
        if x > left && x < right {
            self.points[i][0] = x;
        }
        self.points[i][1] = y;
    }
}

impl Menu {
    pub(super) fn curve_extra_button(&mut self, p: Point) {
        if let Some(Target {
            action: Action::CurveGrid(grid),
            ..
        }) = self.target(p)
        {
            let remove = self
                .curve
                .as_ref()
                .is_some_and(|e| e.nearest(grid, p).is_some());
            self.curve_click(grid, p, remove);
        }
    }

    fn curve_click(&mut self, grid: Rect, p: Point, remove: bool) {
        let Some(editor) = self.curve.as_mut() else {
            return;
        };
        let i = if let Some(i) = editor.nearest(grid, p) {
            if remove {
                editor.points.remove(i);
                return;
            }
            i
        } else {
            if remove || !grid.contains(p) || editor.points.len() >= curve::MAX {
                return;
            }
            let x = ((p[0] - grid.0) / grid.2).clamp(0.01, 0.99);
            let i = editor.points.partition_point(|a| a[0] < x);
            if editor.points.get(i).is_some_and(|a| a[0] == x) {
                return;
            }
            editor.points.insert(i, [x, 0.]);
            i
        };
        editor.drag(grid, i, p);
        self.drag = Some(Drag::Point(i, grid));
    }

    fn leave_curve(&mut self, host: &dyn ClientHost, save: bool) {
        self.drag = None;
        self.hits.clear();
        if let Some(editor) = self.curve.take()
            && save
        {
            let Ok(text) = serde_json::to_string(&editor.points) else {
                return;
            };
            host.set_setting(ID, curve::SETTING, &text);
            curve::load(&text);
            self.put("m.swap_curve", "3".into());
            self.apply(host);
        }
    }

    fn draw_curve(&mut self, d: &mut dyn DrawContext, p: Point, w: f32, h: f32) {
        let t = ((h - 116.) / 2.).floor().min(h - 144.);
        let x = (w / 2.).floor() - 94.;
        let grid = Rect(x + 12., t + 12., 64., 64.);
        caption(d, "Smooth Swapping", Rect(0., t - 38., w, 16.), WHITE);
        let hint = crop(d, "Add or drag points. Right-click to remove.", w - 12.);
        caption(d, &hint, Rect(0., t - 19., w, 12.), GREY);
        fill(d, Rect(x, t, 88., 88.), 0xfa000000);
        for i in 0..=4 {
            let dist = i as f32 * 16.;
            fill(
                d,
                Rect(grid.0 + dist, grid.1, 1., 65.),
                if i == 0 { WHITE } else { 0x10ffffff },
            );
            fill(
                d,
                Rect(grid.0, grid.bottom() - dist, 65., 1.),
                if i == 0 { WHITE } else { 0x10ffffff },
            );
        }
        self.add(Rect(x, t, 88., 88.), Action::CurveGrid(grid));
        self.vanilla(
            d,
            p,
            Rect(x, t + 90., 88., 20.),
            "Reset",
            Action::CurveReset,
            true,
        );
        self.vanilla(
            d,
            p,
            Rect(x, h - 30., 88., 20.),
            "Cancel",
            Action::CurveClose(false),
            true,
        );
        self.vanilla(
            d,
            p,
            Rect(x + 104., h - 30., 88., 20.),
            "Save",
            Action::CurveClose(true),
            true,
        );

        // The preview doesn't hold, send or mutate real inventory stacks.
        let slot = |i: usize| {
            [
                x + 116. + (i % 3) as f32 * 18.,
                t + 17. + (i / 3) as f32 * 18. + if i >= 9 { 14. } else { 0. },
            ]
        };
        let paper = Rect(x + 108., t, 70., 110.);
        fill(d, paper, 0xffc6c6c6);
        border(d, paper, 0xff080808);
        caption(
            d,
            "Preview",
            Rect(paper.0, t + 2., paper.2, 14.),
            0xff404040,
        );
        for i in 0..12 {
            let [sx, sy] = slot(i);
            let r = Rect(sx, sy, 18., 18.);
            fill(d, r, WHITE);
            fill(d, Rect(sx, sy, 17., 17.), 0xff373737);
            fill(
                d,
                Rect(sx + 1., sy + 1., 16., 16.),
                if r.contains(p) {
                    0xffb5b5b5
                } else {
                    0xff8b8b8b
                },
            );
            self.add(r, Action::CurveSlot(i));
        }

        let Some(editor) = self.curve.as_ref() else {
            return;
        };
        let mut prev = grid.bottom();
        for i in 0..=64 {
            let u = i as f32 / 64.;
            let [px, py] = CurveEditor::point(grid, [u, curve::sample(&editor.points, u)]);
            fill(
                d,
                Rect(px, py.min(prev), 1., (py - prev).abs().max(1.)),
                0xffff0000,
            );
            prev = py;
        }
        let hovered = editor.nearest(grid, p);
        let mark = |pos: Point| Rect(pos[0] - 2., pos[1] - 2., 4., 4.);
        for end in [[0., 0.], [1., 1.]] {
            fill(d, mark(CurveEditor::point(grid, end)), WHITE);
        }
        for (i, &point) in editor.points.iter().enumerate() {
            fill(
                d,
                mark(CurveEditor::point(grid, point)),
                if Some(i) == hovered {
                    0xffffff00
                } else {
                    0xffc908ff
                },
            );
        }

        let mut dest = slot(editor.slot);
        if let Some((from, at)) = editor.preview {
            let progress = at.elapsed().as_secs_f32() * 1000.
                / crate::features::number("swap_time").max(1) as f32;
            let offset = 1. - curve::sample(&editor.points, progress);
            let source = slot(from);
            for axis in 0..2 {
                dest[axis] += (source[axis] - dest[axis]) * offset;
            }
        }
        if let Some(item) = editor.item {
            let _ = d.item(item, [dest[0] + 1., dest[1] + 1.], 16.);
        }
        d.text("32", [dest[0] + 6., dest[1] + 10.], WHITE, true);
    }
}
