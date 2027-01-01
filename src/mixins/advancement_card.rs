fn advancement_card(
    game: &Game<'_>,
    batch: &mut HudBatch,
    index: usize,
) -> std::ops::ControlFlow<()> {
    use sodium_options::features::{enabled, number};
    let t = &game.adv.toasts[index];
    if t.is_recipe() { crate::game::ui_motion::TOAST_START.set(batch.vertices.len()); }
    if !enabled("fancy_toasts") || t.is_recipe() {
        return std::ops::ControlFlow::Continue(());
    }
    let active = |item: &&Toast| !item.is_recipe() && item.slot.is_some();
    let before = game.adv.toasts.iter().take(index).filter(active).count() as f32;
    let total = game.adv.toasts.iter().filter(active).count().max(1) as f32;
    let accent = match t.frame {
        Frame::Task => 0xffffde52,
        Frame::Goal => 0xff9bfc91,
        Frame::Challenge => 0xffff92fc,
    };
    let (edge, base, shade) = match number("toast_skin") {
        1 => (0xff99b3db, 0xff25364c, 0xff121a2e),
        2 => (0xffa5dc65, 0xff3a512c, 0xff142415),
        3 => (0xff4cffed, 0xff372262, 0xff0c0b29),
        4 => (0xff787878, 0xff242424, 0xff181818),
        5 => (0xffe8ac63, 0xff624230, 0xff36241a),
        6 => (0xff60bffc, 0xff335696, 0xff1e2846),
        7 => (0xffefc68a, 0xff70573d, 0xff392820),
        _ => (0xff999999, 0xff393939, 0xff161616),
    };
    let [accent, edge, base, shade] =
        [accent, edge, base, shade].map(sodium_options::features::hud_abgr);
    let motion = if enabled("toast_animation") {
        number("toast_motion")
    } else {
        3
    };
    let speed = number("toast_speed") as f32 / 100.;
    let progress = if enabled("toast_animation") {
        t.slide.portion.clamp(0., 1.).powf(1. / speed)
    } else {
        1.
    };
    let elapsed = t.slide.origin.map_or(0., |o| o.elapsed().as_secs_f32()) * speed;
    let spacing = number("toast_padding") as f32;
    // Keep stacked cards above live chat without moving the hotbar or chat itself.
    let mut bottom = batch.height - 39.;
    if game.screen == crate::game::Screen::Playing
        && let Some(top) = crate::game::ui_motion::chat_top()
    {
        bottom = bottom.min(top - 2.).max(4. + total * (32. + spacing));
    }
    let h = ((bottom - 6.) / total - spacing).clamp(32., number("toast_height") as f32);
    let width = (number("toast_width") as f32).min(batch.width - 4.);
    let anchor = number("toast_anchor");
    let bottom_up = matches!(anchor, 1 | 7 | 8);
    let step = h + spacing;
    let stack = total * step - spacing;
    let x = match anchor {
        2 | 4 | 7 => 4.,
        3 | 6 | 8 => batch.width - width - 4.,
        _ => (batch.width - width) * 0.5,
    };
    let top = match anchor {
        1 | 7 | 8 => bottom - stack,
        4..=6 => (batch.height - stack) * 0.5,
        _ => 4.,
    };
    // Clamp the whole stack. Clamping each card makes offset cards overlap.
    let mut x = (x + number("toast_offset_x") as f32).clamp(2., (batch.width - width - 2.).max(2.));
    let mut floor = 2.0f32;
    if game.screen == crate::game::Screen::Playing {
        if matches!(anchor, 2 | 3 | 4 | 6) {
            floor = crate::game::ui_motion::top_corners(game)[matches!(anchor, 3 | 6) as usize].max(2.);
        } else if anchor == 0 && number("toast_offset_x") == 0 && number("toast_offset_y") == 0 {
            let panel = crate::game::ui_motion::panel_bottom(game);
            if panel > 0 {
                // The frame panel is drawn later. Leave a stable gap even as its digits change.
                let occupied = game.gui.atlas.font.width("cpu 000.0  gpu 000.0  wait 000.0 ms").max(120.) + 10.;
                let last = batch.width - width - occupied;
                if last >= 2. {
                    x = x.min(last);
                } else {
                    floor = panel as f32;
                }
            }
        }
    }
    let limit = (bottom - stack).max(2.);
    let mut y = (top + number("toast_offset_y") as f32).clamp(floor.min(limit), limit)
        + if bottom_up {
            total - 1. - before
        } else {
            before
        } * step;
    let icon_delta = match motion {
        1 => {
            y -= (1. - progress) * 80.;
            (elapsed * 13.).sin() * 8. * (-elapsed * 2.).exp()
        }
        2 => {
            x += (1. - progress) * (batch.width - x);
            (elapsed * 16.).cos() * 6. * (-elapsed * 1.7).exp()
        }
        3 => {
            x += (1. - progress) * (batch.width - x);
            0.
        }
        _ => {
            y += if bottom_up {
                (1. - progress) * 100.
            } else {
                -(1. - progress) * 100.
            };
            -(elapsed * 11.).cos() * 22. * (-elapsed * 2.8).exp()
        }
    };
    x = x.round();
    y = y.round();
    let atlas = &game.gui.atlas;
    let first = batch.vertices.len();
    let rim = if number("toast_skin") == 3 {
        accent
    } else {
        edge
    };
    batch.fill(atlas, x + 2., y, width - 4., h, 0xff080808);
    batch.fill(atlas, x, y + 2., width, h - 4., 0xff080808);
    batch.fill(atlas, x + 1., y + 1., width - 2., h - 2., rim);
    batch.fill_gradient(atlas, (x + 3., y + 3., width - 6., h - 6.), base, shade);
    let tall = h >= 54.;
    let cx = if tall {
        x + width * 0.5
    } else {
        x + width * 0.5 + 12.
    };
    let icon_x = if tall { x + width * 0.5 - 8. } else { x + 7. };
    let icon_y = if tall { y + 7. } else { y + (h - 16.) * 0.5 };
    if tall {
        for left in [x + 12., x + width * 0.5 + 17.] {
            batch.fill(atlas, left, y + 14., width * 0.5 - 29., 1., accent);
            batch.fill(atlas, left + 3., y + 16., width * 0.5 - 35., 1., rim);
        }
    }
    game.draw_fake_item(
        batch,
        &t.icon,
        icon_x.floor(),
        (icon_y + icon_delta).floor(),
    );
    let top = if tall { y + 28. } else { y + 6. };
    let available = width - if tall { 14. } else { 36. };
    let mut center = |text: &Text, dy: f32, color: u32| {
        let w = atlas.font.width_text(text);
        let scale = (available / w.max(1.)).min(1.);
        let start = batch.vertices.len();
        batch.text_styled(atlas, text, (cx - w / 2.).floor(), dy, color, true);
        if scale < 1. {
            batch.scale_since(start, cx, dy, scale, scale);
        }
    };
    center(&t.title, top, accent);
    if enabled("toast_desc")
        && let Some(name) = &t.description
    {
        let lines = atlas.font.split(&name.resolve_legacy(), available);
        if h >= 62. && lines.len() == 2 {
            center(&lines[0], top + 12., 0xffffffff);
            center(&lines[1], top + 22., 0xffffffff);
        } else {
            center(name, top + 12., 0xffffffff);
        }
    }
    if motion == 1 {
        let scale = 0.85 + 0.15 * progress;
        batch.scale_since(first, cx, y + h / 2., scale, scale);
    }
    if game.screen != crate::game::Screen::Playing && enabled("toast_transparent") {
        for vertex in &mut batch.vertices[first..] {
            vertex.color = (vertex.color & 0x00ffffff) | (((vertex.color >> 24) / 2) << 24);
        }
    }
    std::ops::ControlFlow::Break(())
}
