//! Expanded view of Horizon's advancement tree. Visibility, positions, items,
//! progress and server tab notifications come from the active game.
use super::{
    Game, HudBatch, Style, TAB_TYPES, Text, frame_sprite, opened_tab, tab_sprite, text_of, ui,
};
use sodium_options::features::{enabled, number};
use std::{cell::RefCell, time::Instant};

#[derive(Clone, Copy)]
enum Hit {
    Tab(usize),
    Next,
    Previous,
    Reset,
}
#[derive(Default)]
struct Canvas {
    zoom: f32,
    page: usize,
    pages: usize,
    area: [f32; 4],
    done: [f32; 4],
    targets: Vec<([f32; 4], Hit)>,
    hover: Option<(usize, Instant)>,
}
thread_local! {static STATE:RefCell<Canvas>=RefCell::default();}
fn hit(p: (f32, f32), [x, y, w, h]: [f32; 4]) -> bool {
    ui::hovered(p, x, y, w, h)
}
fn default_zoom() -> f32 {
    number("adv_zoom") as f32 / 100.
}

pub fn press(game: &mut Game<'_>) -> bool {
    let cursor = game.cursor.input();
    STATE.with_borrow_mut(|s| {
        if hit(cursor, s.done) || s.zoom == 0. {
            return false;
        }
        if let Some(&(_, target)) = s.targets.iter().find(|(r, _)| hit(cursor, *r)) {
            game.audio.play_button_click();
            match target {
                Hit::Tab(i) => {
                    if let Some(a) = game.adv.tree.list.get(i) {
                        game.send(
                            horizon_protocol::packets::play::Serverbound::SeenAdvancements(
                                opened_tab(&a.id),
                            ),
                        );
                        if game.adv_ui.tab != Some(i) {
                            game.adv_ui.tab = Some(i);
                            game.adv_ui.scroll = None;
                        }
                    }
                }
                Hit::Previous => s.page = s.page.saturating_sub(1),
                Hit::Next => s.page = (s.page + 1).min(s.pages.saturating_sub(1)),
                Hit::Reset => game.adv_ui.scroll = None,
            }
        } else if hit(cursor, s.area) {
            game.adv_ui.drag = Some(cursor);
        }
        true
    })
}
pub fn zoom(g: &mut Game<'_>, amount: f32) {
    STATE.with_borrow_mut(|s| {
        let p = g.cursor.input();
        if s.zoom <= 0. || !hit(p, s.area) {
            return;
        }
        let step = number("adv_step") as f32 / 100.;
        let next =
            (s.zoom + amount * if enabled("adv_invert") { -step } else { step }).clamp(0.35, 3.);
        let ratio = (next / s.zoom) as f64;
        if let Some((x, y)) = g.adv_ui.scroll.as_mut() {
            *x = *x * ratio + f64::from(p.0 - s.area[0]) * (1. - ratio);
            *y = *y * ratio + f64::from(p.1 - s.area[1]) * (1. - ratio);
        }
        s.zoom = next;
    });
}
fn pan(min: i32, max: i32, zoom: f32, visible: f32, current: Option<f64>) -> f32 {
    let lo = visible - zoom * max as f32;
    let hi = -zoom * min as f32;
    let center = (lo + hi) * 0.5;
    if lo > hi {
        center.floor()
    } else {
        (current.map_or(center, |v| v as f32)).clamp(lo, hi).floor()
    }
}
fn details(g: &Game<'_>, b: &mut HudBatch, i: usize, at: Instant, accent: u32) {
    let a = &g.adv.tree.list[i];
    let (mut lines, desc, _) = g.adv_widget_text(i);
    let (n, total) = g.adv.progress.counts(a);
    let color = if g.adv_done(i) {
        accent & 0xffffff
    } else {
        0xffda82
    };
    for line in &mut lines {
        *line = line.clone().with_style(&Style::color(color));
    }
    if enabled("adv_descriptions") {
        lines.extend(desc);
    }
    if enabled("adv_counts") {
        lines.push(
            Text::literal(format!("{n} / {total} requirements")).with_style(&Style::color(color)),
        );
    }
    let mode = number("adv_details");
    if mode < 2 && (!enabled("adv_shift") || g.has_shift_down()) {
        let has = |r: &Vec<String>| r.iter().any(|id| g.adv.progress.has(&a.id, id));
        let criteria = a
            .requirements
            .iter()
            .filter(|r| mode == 0 || !has(r))
            .collect::<Vec<_>>();
        let count = criteria.len();
        let page_size = ((b.height / 10.) as usize)
            .saturating_sub(lines.len() + 5)
            .clamp(1, 8);
        let page = at.elapsed().as_secs() as usize / number("adv_rotation") as usize
            % count.div_ceil(page_size).max(1);
        for r in criteria.into_iter().skip(page * page_size).take(page_size) {
            let done = has(r);
            let name = r
                .iter()
                .map(|x| x.strip_prefix("minecraft:").unwrap_or(x))
                .collect::<Vec<_>>()
                .join(" or ")
                .replace('_', " ");
            let mut label = format!("{} {name}", if done { "[+]" } else { "[ ]" });
            let mut cut = false;
            while g.gui.atlas.font.width(&label) > b.width.min(285.) - 42. && !label.is_empty() {
                label.pop();
                cut = true;
            }
            if cut {
                label.push_str("...");
            }
            let mark = if done { 0x81ea90 } else { 0xc7c7c7 };
            let (marker, caption) = label.split_at_checked(3).unwrap_or((&label, ""));
            let mut line = Text::literal(marker).with_style(&Style::color(mark));
            let name_color = if enabled("adv_colored") {
                mark
            } else {
                0xffffff
            };
            line.push(Text::literal(caption).with_style(&Style::color(name_color)));
            lines.push(line);
        }
        if count > page_size {
            lines.push(Text::literal(format!(
                "{} / {}",
                page + 1,
                count.div_ceil(page_size)
            )));
        }
    }
    ui::tooltip(b, &g.gui.atlas, &lines, g.cursor.pixel());
}

pub fn draw(g: &mut Game<'_>, b: &mut HudBatch) {
    horizon_client::widgets::begin_screen(|| {
        horizon_client::widgets::ScreenInfo::new(
            "advancements",
            Text::translate("gui.advancements", &[]).plain().to_string(),
        )
    });
    let mut view = g.adv_view();
    let tree = g.adv.tree.clone();
    let title = |i: usize| {
        tree.list[i]
            .display
            .as_ref()
            .map(|d| text_of(&d.title))
            .unwrap_or_else(|| Text::translate("gui.advancements", &[]))
    };
    if number("adv_order") == 1 {
        view.tabs
            .sort_by_cached_key(|&i| title(i).plain().to_lowercase());
    }
    let (w, h) = (b.width, b.height);
    let cursor = g.cursor.pixel();
    let size = number("adv_size") as f32 / 100.;
    let width = ((w - 24.) * size).floor();
    let height = ((h - 88.) * size).floor().max(36.);
    let x = ((w - width) / 2.).floor();
    let y = (49. + (h - 88. - height) / 2.).floor();
    let tint = match number("adv_tint") {
        1 => 0xff6bf097,
        2 => 0xff6ce2ff,
        3 => 0xffc694ff,
        _ => 0xffffffff,
    };
    ui::menu_background(b, &g.gui.atlas, 0., 0., w, h, true);
    g.draw_screen_phase(b, horizon_client::screen_draw::RenderPhase::Background);
    STATE.with_borrow_mut(|s| {
        let tab = g.adv_ui.tab;
        let slots = ((width - 35.) / 29.).floor().max(1.) as usize;
        s.pages = view.tabs.len().div_ceil(slots).max(1);
        s.page = s.page.min(s.pages - 1);
        s.area = [x, y, width, height];
        s.done = [(w / 2. - 100.).floor(), h - 27., 200., 20.];
        s.targets.clear();
        if g.adv_ui.scroll.is_none() || s.zoom <= 0. {
            s.zoom = default_zoom();
            s.page = view.tabs.iter().position(|i| Some(*i) == tab).unwrap_or(0) / slots;
            s.hover = None;
        }
        let z = s.zoom;
        let (x0, y0, x1, y1) = view.bounds;
        let sx = pan(x0, x1, z, width, g.adv_ui.scroll.map(|p| p.0));
        let sy = pan(y0, y1, z, height, g.adv_ui.scroll.map(|p| p.1));
        g.adv_ui.scroll = Some((sx.into(), sy.into()));
        let a = &g.gui.atlas;
        let mut root_tip = None;
        for (n, &i) in view
            .tabs
            .iter()
            .skip(s.page * slots)
            .take(slots)
            .enumerate()
        {
            let left = x + n as f32 * 29.;
            let top = y - 47.;
            let active = tab == Some(i);
            let r = [left, top, 28., 30.];
            s.targets.push((r, Hit::Tab(i)));
            if hit(cursor, r) {
                root_tip = Some(title(i));
            }
            b.sprite_scaled(
                a,
                &tab_sprite(TAB_TYPES[0], n, slots, active),
                left,
                top,
                28.,
                32.,
                0xffffffff,
            );
            if let Some(d) = tree.list[i].display.as_ref() {
                g.draw_fake_item(b, &d.icon, left + 6., top + 9.);
            }
        }
        if s.pages > 1 {
            for (off, target, label) in [(32., Hit::Previous, "<"), (15., Hit::Next, ">")] {
                let r = [x + width - off, y - 41., 16., 20.];
                s.targets.push((r, target));
                ui::button(
                    b,
                    a,
                    r[0],
                    r[1],
                    16.,
                    20.,
                    &Text::literal(label),
                    true,
                    hit(cursor, r),
                );
            }
        }
        for (off, c) in [(0., 0xff050505), (1., 0xfff6f6f6), (3., 0xffb5b5b5)] {
            b.fill(
                a,
                x - 6. + off,
                y - 18. + off,
                width + 12. - 2. * off,
                height + 24. - 2. * off,
                c,
            );
        }
        b.fill(a, x - 1., y - 1., width + 2., height + 2., 0xff272727);
        let mut hovered = None;
        if let Some(root) = tab {
            let bg = tree.list[root]
                .display
                .as_ref()
                .and_then(|d| d.background.as_deref())
                .unwrap_or("");
            let start = b.vertices.len();
            for col in -1..=(width / 16.) as i32 {
                for row in -1..=(height / 16.) as i32 {
                    b.sprite_scaled(
                        a,
                        bg.strip_prefix("minecraft:").unwrap_or(bg),
                        x + sx.rem_euclid(16.) + 16. * col as f32,
                        y + sy.rem_euclid(16.) + 16. * row as f32,
                        16.,
                        16.,
                        0xffffffff,
                    );
                }
            }
            let visible = |i: usize| {
                tree.list[i]
                    .display
                    .as_ref()
                    .is_some_and(|d| !d.hidden || g.adv_done(i))
            };
            let total = view.widgets.iter().filter(|&&i| visible(i)).count();
            let completed = view.widgets.iter().filter(|&&i| g.adv_done(i)).count();
            let info = format!("{completed} / {total}");
            let pos = |i: usize| {
                let (px, py) = g
                    .adv_ui
                    .cache
                    .as_ref()
                    .and_then(|c| c.pos[i])
                    .unwrap_or_default();
                (x + sx + px as f32 * z, y + sy + py as f32 * z)
            };
            let lines = number("adv_lines");
            if lines != 2 {
                for &i in &view.widgets {
                    let Some(p) = view.parent[i] else { continue };
                    if !visible(i) || !visible(p) {
                        continue;
                    }
                    let (px, py) = pos(p);
                    let (mx, my) = pos(i);
                    let (x0, y0, x1, y1) = (px + 14. * z, py + 13. * z, mx + 14. * z, my + 13. * z);
                    let col = if g.adv_done(i) { tint } else { 0xffeeeeee };
                    if lines == 1 {
                        let dx = x1 - x0;
                        let dy = y1 - y0;
                        let f = z / dx.hypot(dy).max(1.);
                        let (ox, oy) = (-dy * f, dx * f);
                        let (tl, tr, bl, br) = (
                            [x0 - ox, y0 - oy],
                            [x1 - ox, y1 - oy],
                            [x0 + ox, y0 + oy],
                            [x1 + ox, y1 + oy],
                        );
                        b.fill_triangle(a, [tl, tr, bl], col);
                        b.fill_triangle(a, [bl, tr, br], col);
                    } else {
                        let mid = ((x0 + x1) * 0.5).floor();
                        for (d, c) in [(1., 0xff000000), (0., col)] {
                            b.fill(
                                a,
                                x0.min(mid) - d,
                                y0 - d,
                                (mid - x0).abs() + 2. * d + 1.,
                                1. + 2. * d,
                                c,
                            );
                            b.fill(
                                a,
                                mid - d,
                                y0.min(y1) - d,
                                1. + 2. * d,
                                (y1 - y0).abs() + 2. * d + 1.,
                                c,
                            );
                            b.fill(
                                a,
                                mid.min(x1) - d,
                                y1 - d,
                                (x1 - mid).abs() + 2. * d + 1.,
                                1. + 2. * d,
                                c,
                            );
                        }
                    }
                }
            }
            for &i in &view.widgets {
                if !visible(i) {
                    continue;
                }
                let Some(d) = &tree.list[i].display else {
                    continue;
                };
                let (px, py) = pos(i);
                if px > x + width || py > y + height || px + 27. * z < x || py + 26. * z < y {
                    continue;
                }
                let done = g.adv_done(i);
                b.sprite_scaled(
                    a,
                    frame_sprite(d.frame, done),
                    px + z,
                    py,
                    26. * z,
                    26. * z,
                    if done { tint } else { 0xffffffff },
                );
                let icon = b.vertices.len();
                g.draw_fake_item(b, &d.icon, px + 6., py + 5.);
                b.scale_since(icon, px, py, z, z);
                if hit(cursor, s.area) && hit(cursor, [px + z, py, 26. * z, 26. * z]) {
                    hovered = Some(i);
                }
            }
            b.clip_since(start, x, y, x + width, y + height);
            let right = x + width - a.font.width(&info) - 2.;
            if enabled("adv_title") {
                let start = b.vertices.len();
                b.text_styled(a, &title(root), x, y - 12., 0xff303030, false);
                b.clip_since(start, x, y - 14., (right - 4.).max(x), y);
            }
            b.text(a, &info, right, y - 12., 0xff303030, false);
            if enabled("adv_show_coords") && hit(cursor, s.area) {
                let grid_x = ((cursor.0 - x - sx) / z).floor() as i32;
                let grid_y = ((cursor.1 - y - sy) / z).floor() as i32;
                let label = format!("{grid_x},{grid_y}");
                let left = cursor.0.min((x + width - a.font.width(&label) - 2.).max(x));
                b.text(a, &label, left, (cursor.1 - 12.).max(y), 0xffffffff, true);
            }
        } else {
            let label = Text::translate("advancements.empty", &[]);
            b.text_styled(
                a,
                &label,
                (w - a.font.width_text(&label)) / 2.,
                y + height / 2. - 5.,
                0xffffffff,
                true,
            );
        }
        let reset = [x + width - 51., h - 27., 51., 20.];
        if reset[0] >= s.done[0] + 204. {
            ui::button(
                b,
                a,
                reset[0],
                reset[1],
                51.,
                20.,
                &Text::literal(format!("{:.0}%", z * 100.)),
                true,
                hit(cursor, reset),
            );
            s.targets.push((reset, Hit::Reset));
        }
        ui::action_button(
            b,
            a,
            horizon_client::widgets::Action::Done,
            s.done[0],
            s.done[1],
            200.,
            20.,
            &Text::translate("gui.done", &[]),
            true,
            hit(cursor, s.done),
        );
        g.draw_screen_phase(b, horizon_client::screen_draw::RenderPhase::Foreground);
        if enabled("adv_tips")
            && let Some(i) = hovered
        {
            let at = s
                .hover
                .filter(|(id, _)| *id == i)
                .map(|(_, t)| t)
                .unwrap_or_else(Instant::now);
            s.hover = Some((i, at));
            if at.elapsed().as_millis() < number("adv_delay") as u128 {
                return;
            }
            if enabled("adv_fade") {
                b.fill(
                    a,
                    x,
                    y,
                    width,
                    height,
                    ((at.elapsed().as_secs_f32() * 480.).min(75.) as u32) << 24,
                );
            }
            details(g, b, i, at, tint);
        } else {
            s.hover = None;
        }
        if enabled("adv_tips")
            && let Some(t) = root_tip
        {
            ui::tooltip(b, a, &[t], cursor);
        }
    });
}
