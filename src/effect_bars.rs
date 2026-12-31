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
    if effect.ambient && enabled("bar_beacons") && peak - left < 90 {
        return;
    }
    let t = (left as f32 - g.clock.camera_fraction() as f32).max(0.) / peak.max(1) as f32;
    let area = if inventory { 24. } else { 18. };
    let width = (area * sodium_options::features::number("bar_width") as f32 / 100.).round();
    let thickness = sodium_options::features::number("bar_height") as f32;
    let top = if inventory { 3. } else { 2. };
    let height = if inventory { 32. } else { 24. };
    let y = y as f32
        + if enabled("bar_bottom") {
            height - top - thickness
        } else {
            top
        };
    let x = x as f32 + (area - width) * 0.5 + if inventory { 4. } else { 3. };
    let color = if left <= 20 * sodium_options::features::number("bar_warn") {
        0xff5555
    } else if enabled("bar_color") {
        horizon_client_core::potions::effect(effect.id).map_or(0xffffff, |d| d.shown_color())
    } else {
        0xffffff
    };
    let filled = (t * width).round().clamp(0., width);
    let alpha = (sodium_options::features::number("bar_opacity") as u32 * 255 / 100) << 24;
    let reverse = enabled("bar_reverse");
    if filled > 0. {
        draw.fill(
            &g.gui.atlas,
            if reverse { x + width - filled } else { x },
            y,
            filled,
            thickness,
            alpha | (color & 0xffffff),
        );
    }
    if filled < width && enabled("bar_back") {
        draw.fill(
            &g.gui.atlas,
            if reverse { x } else { x + filled },
            y,
            width - filled,
            thickness,
            0x80000000,
        );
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
                bar(g, draw, effect, *x - 3, *y - 3, false);
            }
        }
    }
}

pub fn inventory(g: &Game<'_>, draw: &mut HudBatch, panels: &[EffectPanel<'_>]) {
    if enabled("bar_inventory") {
        for panel in panels {
            bar(g, draw, panel.effect, panel.x, panel.y, true);
        }
    }
}
