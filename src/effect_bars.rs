use super::Game;
use horizon_client::{
    effects::EffectInstance, hud::HudBatch, hud_layout::GuiDraw, inventory_effects::EffectPanel,
};
use sodium_options::features::enabled;
use std::cell::RefCell;
use std::collections::HashMap;

thread_local! {
    static AGES: RefCell<HashMap<&'static str, (i32, i32, i32, i64)>> = RefCell::default();
}

fn bar(
    g: &Game<'_>,
    draw: &mut HudBatch,
    effect: &EffectInstance,
    x: i32,
    y: i32,
    inventory: bool,
    size: [i32; 2],
) {
    let left = effect.duration;
    if left <= 0 || !effect.show_icon && !inventory {
        return;
    }
    let tick = g.world.game_time;
    let peak = AGES.with_borrow_mut(|seen| {
        let slot = seen
            .entry(effect.id)
            .or_insert((left, left, effect.amplifier, tick));
        if tick < slot.3
            || tick - slot.3 > i64::from(slot.1) + 1
            || left > slot.1
            || effect.amplifier != slot.2
        {
            slot.0 = left;
        }
        *slot = (slot.0, left, effect.amplifier, tick);
        slot.0
    });
    use horizon_client_core::potions::{self, Category};
    use sodium_options::{better_f3::PALETTE, features::number};
    let max = number("bar_max_time");
    if (effect.ambient && enabled("bar_beacons") && peak - left < number("bar_ambient"))
        || (max > 0 && left > max * 20)
    {
        return;
    }
    let t = (left as f32 - g.clock.camera_fraction() as f32) / peak.max(1) as f32;
    let rects = sodium_options::status::bars(inventory, size, t);
    let palette = |key| PALETTE[number(key) as usize];
    let color = if left <= 20 * number("bar_warn") {
        0xff5555
    } else if enabled("bar_color") {
        potions::effect(effect.id).map_or(0xffffff, |d| match number("bar_mode") {
            1 => {
                if d.category == Category::Harmful {
                    0xff5555
                } else {
                    0x5555ff
                }
            }
            2 => palette(match d.category {
                Category::Beneficial => "bar_good",
                Category::Harmful => "bar_bad",
                Category::Neutral => "bar_neutral",
            }),
            _ => d.shown_color(),
        })
    } else {
        0xffffff
    };
    let alpha = (number("bar_opacity") as u32 * 255 / 100) << 24;
    let track_alpha = (number("bar_track_alpha") as u32 * 255 + 50) / 100 << 24;
    let colors = [
        alpha | (color & 0xffffff),
        track_alpha | palette("bar_track"),
    ];
    for (i, [dx, dy, w, h]) in rects.into_iter().enumerate() {
        if w > 0 && h > 0 && (i == 0 || enabled("bar_back")) {
            draw.fill(
                &g.gui.atlas,
                (x + dx) as f32,
                (y + dy) as f32,
                w as f32,
                h as f32,
                sodium_options::features::hud_abgr(colors[i]),
            );
        }
    }
}

pub fn hud(g: &Game<'_>, draw: &mut HudBatch, commands: &[GuiDraw]) {
    if !enabled("bar_hud") {
        return;
    }
    for command in commands {
        if let GuiDraw::Sprite {
            sprite,
            x,
            y,
            w: 18,
            h: 18,
            ..
        } = command
        {
            let (ns, name) = sprite
                .split_once(':')
                .unwrap_or(("minecraft", sprite.as_ref()));
            let Some(path) = name.strip_prefix("mob_effect/") else {
                continue;
            };
            if let Some(effect) = g
                .potions
                .effects
                .list
                .iter()
                .find(|e| e.id.split_once(':').unwrap_or(("minecraft", e.id)) == (ns, path))
            {
                bar(g, draw, effect, *x - 3, *y - 3, false, [24, 24]);
            }
        }
    }
}

pub fn inventory(g: &Game<'_>, draw: &mut HudBatch, panels: &[EffectPanel<'_>]) {
    if enabled("bar_inventory") {
        for (i, panel) in panels.iter().enumerate() {
            let height = if i + 1 == panels.len() {
                32
            } else {
                panel.spacing.min(32)
            };
            if height > 4 {
                bar(
                    g,
                    draw,
                    panel.effect,
                    panel.x,
                    panel.y,
                    true,
                    [panel.width, height],
                );
            }
        }
    }
}
