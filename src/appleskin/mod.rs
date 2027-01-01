// AppleSkin (Horizon) 0.2.1 by Jorungandr, MIT. See the root LICENSE.
mod logic;
use crate::features::{enabled, number};
use logic::{SATURATION, cell_color, icon_origin, parse_food, saturation_icons, tooltip_lines};
use mod_api::{ClientHost, ComponentId, GuiLayerPostEvent, ItemResource, ItemTooltipEvent, Text};

fn active(host: &dyn ClientHost) -> bool {
    // Horizon fixes native mods at process startup. Never double-draw a separate AppleSkin install.
    static EXTERNAL: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    !*EXTERNAL.get_or_init(|| host.loaded_mod_ids().iter().any(|id| id == "appleskin_hzn"))
        && host.setting_bool("appleskin").unwrap_or(true)
}

pub fn gui_layer_post(host: &dyn ClientHost, event: &mut GuiLayerPostEvent<'_>) {
    // Paint above hunger but below menus and container tooltips, respecting F1.
    if crate::mount_hud::hides_saturation()
        || host.hud_layer_bounds("minecraft:player_health").is_none()
        || host.is_paused()
        || !active(host)
        || !host.setting_bool("show_saturation").unwrap_or(true)
    {
        return;
    }
    // The hunger bar is drawn for a survival player only.
    let Some(player) = host.local_player() else {
        return;
    };
    if player.is_creative(host).unwrap_or(false) || player.is_spectator(host).unwrap_or(false) {
        return;
    }
    let Some(food) = player.food(host) else {
        return;
    };
    let [width, height] = event.draw.size();

    // Draw our original golden-brown saturation icons pixel by pixel, in
    // the palette chosen for this port. Each icon is a 9x9 ASCII grid;
    // '.' cells are transparent and skipped.
    let alpha = (number("food_alpha") as u32 * 255 / 100) << 24;
    let rise = number("food_lift") as f32 + if enabled("food_above") { 10. } else { 0. };
    for (index, frame) in saturation_icons(food.saturation) {
        let [ox, oy] = icon_origin(width, height, index);
        for (row, line) in SATURATION[frame].iter().enumerate() {
            for (col, ch) in line.bytes().enumerate() {
                if let Some(argb) = cell_color(ch) {
                    event.draw.fill(
                        [ox + col as f32, oy + row as f32 - rise, 1.0, 1.0],
                        alpha | (argb & 0xffffff),
                    );
                }
            }
        }
    }
}

pub fn item_tooltip(host: &dyn ClientHost, event: &mut ItemTooltipEvent<'_>) {
    if !active(host) || !host.setting_bool("show_tooltip").unwrap_or(true) {
        return;
    }
    // Read the *effective* component of the actual stack, not the item's
    // prototype default: a stack can override or remove `minecraft:food`,
    // and that is the value the player is actually looking at.
    let Some(food_id) = ComponentId::new("minecraft:food") else {
        return;
    };
    let resource = ItemResource::of(event.stack);
    let Some(tag) = resource.value(host, &food_id) else {
        return;
    };
    let Some(value) = parse_food(&tag) else {
        return;
    };
    for (line, rgb) in tooltip_lines(value) {
        if !enabled(if line.starts_with("Hunger") {
            "food_hunger"
        } else {
            "food_sat"
        }) {
            continue;
        }
        let mut text = Text::literal(line);
        if enabled("food_colors") {
            text.style.color = Some(format!("#{:06X}", rgb & 0x00FF_FFFF));
        }
        // Trailing u32 is RGBA: a bare 0xRRGGBB has alpha 0 and hides the
        // line. u32::MAX keeps the colour set on the Text above.
        event.lines.push((text, u32::MAX));
    }
}
