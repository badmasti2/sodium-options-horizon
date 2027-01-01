//! Read the container component on the existing stack. Never touch the inventory.
use super::{Game, ItemStack};
use horizon_client::hud::{HudBatch, rgba};
use sodium_options::features::enabled;
use std::cell::RefCell;

struct Preview {
    name: String,
    color: [u8; 3],
    slots: Vec<Option<ItemStack>>,
    cols: usize,
    at: [f32; 2],
    full: bool,
    held: bool,
    visible: bool,
}
thread_local! {static BOX:RefCell<Option<Preview>>=const{RefCell::new(None)};}

fn color(name: &str) -> [u8; 3] {
    if !enabled("colored_boxes") {
        return [255; 3];
    }
    match name
        .trim_start_matches("minecraft:")
        .trim_end_matches("_shulker_box")
    {
        "white" => [249, 255, 254],
        "orange" => [249, 128, 29],
        "magenta" => [199, 78, 189],
        "light_blue" => [58, 179, 218],
        "yellow" => [254, 216, 61],
        "lime" => [128, 199, 31],
        "pink" => [243, 139, 170],
        "gray" => [71, 79, 82],
        "light_gray" => [157, 157, 151],
        "cyan" => [22, 156, 156],
        "purple" => [137, 50, 184],
        "blue" => [60, 68, 170],
        "brown" => [131, 84, 50],
        "green" => [94, 124, 22],
        "red" => [176, 46, 38],
        "black" => [29, 29, 33],
        "shulker_box" => [151, 103, 151],
        _ => [255; 3],
    }
}
pub fn begin(game: &Game<'_>, slots: usize) {
    BOX.with_borrow_mut(|cell| {
        if !enabled("previews") || !enabled("box_lock") || slots == 0 || !game.has_control_down() {
            *cell = None;
        } else if let Some(b) = cell {
            b.held = b.visible;
        }
    });
}
pub fn tooltip(game: &Game<'_>, stack: &ItemStack, x: f32, y: f32) -> bool {
    if !enabled("previews") {
        return false;
    }
    if BOX.with_borrow(|b| b.as_ref().is_some_and(|b| b.held)) {
        return true;
    }
    let is_box = stack.item.ends_with("shulker_box");
    let contents = stack
        .data()
        .map(|s| s.container.as_slice())
        .unwrap_or_default();
    if !is_box && (!enabled("box_other") || contents.is_empty()) {
        return false;
    }
    if !horizon_client::item_tooltip::tooltip_display(stack).shows("minecraft:container") {
        return false;
    }
    let mode = sodium_options::features::number("box_mode");
    let (show, full) = sodium_options::features::box_preview(mode, game.has_shift_down(), game.modifiers.alt_key());
    if !show && !enabled("box_hints") {
        return false;
    }
    let mut slots: Vec<Option<ItemStack>> = Vec::new();
    if full {
        let n = if is_box {
            27
        } else {
            contents
                .iter()
                .map(|(i, _)| *i as usize + 1)
                .max()
                .unwrap_or(9)
                .max(9)
        };
        slots.resize(n.min(256), None);
        for (slot, item) in contents {
            if let Some(entry) = slots.get_mut(*slot as usize) {
                *entry = Some(item.clone());
            }
        }
    } else if show {
        let merge = sodium_options::features::number("box_merge");
        // Component order can differ from the slot order, especially for custom items.
        let mut entries = contents.iter().take(256).collect::<Vec<_>>();
        entries.sort_by_key(|(i, _)| *i);
        for (_, item) in entries {
            if let Some(existing) = slots.iter_mut().flatten().find(|it| {
                it.item == item.item && (merge != 0 || (it.damage == item.damage && it.same_extra(item)))
            }) {
                existing.count = existing.count.saturating_add(item.count);
            } else if merge == 2 {
                slots.push(Some(ItemStack::new(&item.item, item.count)));
            } else {
                slots.push(Some(item.clone()));
            }
        }
        if sodium_options::features::number("box_order") == 0 {
            slots.sort_by_key(|s| std::cmp::Reverse(s.as_ref().map_or(0, |v| v.count)));
        }
    }
    let max_cols = if full {
        9
    } else {
        sodium_options::features::number("box_columns") as usize
    };
    let cols = slots.len().clamp(1, max_cols);
    BOX.with_borrow_mut(|b| {
        *b = Some(Preview {
            name: game.stack_hover_name(stack),
            color: color(&stack.item),
            slots,
            cols,
            at: [x, y],
            full,
            held: enabled("box_lock") && game.has_control_down() && show,
            visible: show,
        })
    });
    true
}
pub fn draw(game: &Game<'_>, batch: &mut HudBatch) {
    BOX.with_borrow(|cell| {
        let Some(b) = cell else { return };
        let atlas = &game.gui.atlas;
        let rows = b.slots.len().max(1).div_ceil(b.cols);
        let grid_w = 14. + 18. * b.cols as f32;
        let grid_h = 14. + 18. * rows as f32;
        let title_w = HudBatch::text_width(atlas, &b.name);
        let hint = !b.held && enabled("box_lock") && enabled("box_hints");
        let footer = if !hint {
            0.
        } else if b.full {
            HudBatch::text_width(atlas, "Ctrl: Lock Full Preview")
        } else {
            HudBatch::text_width(atlas, "Ctrl: Lock Preview")
        };
        let width = title_w
            .max(footer)
            .max(if b.visible { grid_w } else { 142. })
            .min((batch.width - 10.).max(1.));
        let height = if b.visible {
            14. + grid_h + if hint { 12. } else { 0. }
        } else {
            35.
        };
        let [mx, my] = b.at;
        let x = if mx + width + 16. <= batch.width {
            mx + 12.
        } else {
            mx - width - 12.
        }
        .clamp(5., (batch.width - width - 5.).max(5.));
        // Keep the grid anchored when locking removes its footer.
        let anchor_h = if b.visible && enabled("box_lock") && enabled("box_hints") { 26. + grid_h } else { height };
        let y = (my - 12.).clamp(5., (batch.height - anchor_h - 5.).max(5.));
        batch.fill(
            atlas,
            x - 4.,
            y - 4.,
            width + 8.,
            height + 8.,
            rgba(16, 0, 16, 240),
        );
        batch.fill(atlas, x - 3., y - 3., width + 6., 1., rgba(80, 0, 255, 128));
        batch.fill(
            atlas,
            x - 3.,
            y + height + 2.,
            width + 6.,
            1.,
            rgba(40, 0, 127, 128),
        );
        batch.text(atlas, &b.name, x, y, 0xffffffff, true);
        if !b.visible {
            batch.text(
                atlas,
                if sodium_options::features::number("box_mode") == 3 {
                    "Shift: Full Preview"
                } else {
                    "Shift: Compact Preview"
                },
                x,
                y + 13.,
                0xffaaaaaa,
                true,
            );
            let alt = if sodium_options::features::number("box_mode") == 3 {
                "Shift + Alt: Compact"
            } else {
                "Shift + Alt: Full"
            };
            batch.text(atlas, alt, x, y + 24., 0xffaaaaaa, true);
            return;
        }
        let [r, g, blue] = b.color;
        let (gx, gy) = (x, y + 12.);
        let sprite = atlas
            .sprites
            .get("sodium_options:gui/sprites/shulker_box_tooltip");
        if let Some(tile) = sprite {
            // ShulkerBoxTooltip's 32px nine-slice has a seven-pixel border
            // and an unscaled 18px center for each item cell.
            let axis = |i: usize, count: usize| match i {
                0 => (0., 0., 7.),
                i if i > count => (7. + 18. * count as f32, 25., 7.),
                i => (7. + 18. * (i - 1) as f32, 7., 18.),
            };
            let (du, dv) = ((tile.u1 - tile.u0) / 32., (tile.v1 - tile.v0) / 32.);
            for j in 0..rows + 2 {
                let (dy, v, h) = axis(j, rows);
                for i in 0..b.cols + 2 {
                    let (dx, u, w) = axis(i, b.cols);
                    let mut region = *tile;
                    region.u0 = tile.u0 + du * u;
                    region.u1 = region.u0 + du * w;
                    region.v0 = tile.v0 + dv * v;
                    region.v1 = region.v0 + dv * h;
                    batch.rect_uv(gx + dx, gy + dy, w, h, region, rgba(r, g, blue, 255));
                }
            }
        } else {
            let border = |batch: &mut HudBatch, step: f32, alpha: f32| {
                let c = |v: u8| (v as f32 * alpha).min(255.) as u8;
                batch.fill(
                    atlas,
                    gx + step,
                    gy + step,
                    grid_w - 2. * step,
                    grid_h - 2. * step,
                    rgba(c(r), c(g), c(blue), 255),
                );
            };
            border(batch, 0., 0.25);
            border(batch, 1., 1.3);
            border(batch, 3., 0.86);
        }
        let (cx, cy) = game.cursor.pixel();
        let mut hovered = None;
        for i in 0..rows * b.cols {
            let px = gx + 8. + 18. * (i % b.cols) as f32;
            let py = gy + 8. + 18. * (i / b.cols) as f32;
            if sprite.is_none() || i >= b.slots.len() {
                batch.fill(
                    atlas,
                    px - 1.,
                    py - 1.,
                    18.,
                    18.,
                    rgba(0, 0, 0, if i < b.slots.len() { 64 } else { 112 }),
                );
            }
            if let Some(Some(item)) = b.slots.get(i) {
                game.draw_item_model(batch, item, px, py);
                let short =
                    (item.count >= 1000).then(|| format!("{:.1}k", item.count as f32 / 1000.));
                let short = if !enabled("box_counts") {
                    Some(String::new())
                } else if enabled("box_abbrev") {
                    short
                } else {
                    None
                };
                game.paint_item_decorations(batch, item, px, py, short);
                if b.held
                    && enabled("box_hover")
                    && (px..px + 16.).contains(&cx)
                    && (py..py + 16.).contains(&cy)
                {
                    batch.fill(atlas, px, py, 16., 16., rgba(255, 255, 255, 112));
                    hovered = Some(item);
                }
            }
        }
        if hint {
            batch.text(
                atlas,
                if b.full {
                    "Ctrl: Lock Full Preview"
                } else {
                    "Ctrl: Lock Preview"
                },
                x,
                gy + grid_h + 3.,
                0xffaaaaaa,
                true,
            );
        }
        if let Some(item) = hovered {
            game.draw_tooltip_lines(batch, &[(game.stack_hover_name(item), 0xffffffff)], cx, cy);
        }
    });
}
