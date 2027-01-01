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

pub const REGEN_RULE: &str = "minecraft:natural_health_regeneration";
pub static REGEN: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);

pub fn read_rule(host: &dyn mod_api::ServerHost) {
    if let Some(mod_api::GameRuleValue::Bool(value)) = host
        .level("minecraft:overworld")
        .and_then(|level| level.game_rules(host).ok())
        .and_then(|rules| {
            rules
                .into_iter()
                .find(|(name, _)| name == REGEN_RULE)
                .map(|(_, value)| value)
        })
    {
        REGEN.store(value, std::sync::atomic::Ordering::Relaxed);
    }
}

fn held(host: &dyn ClientHost, hand: mod_api::Hand, full: bool) -> Option<logic::Preview> {
    let stack = host.local_held_stack(hand)?;
    let item = ItemResource::of(&stack);
    let food_tag = item.value(host, &ComponentId::new("minecraft:food")?)?;
    let food = parse_food(&food_tag)?;
    if !food.saturation.is_finite()
        || full && !matches!(food_tag.get("can_always_eat"), Some(mod_api::Tag::Byte(1)))
    {
        return None;
    }
    let usage = item.value(host, &ComponentId::new("minecraft:consumable")?)?;
    let (rotten, regen) = logic::effects(&usage);
    Some(logic::Preview {
        food,
        rotten,
        regen,
    })
}

// Like AppleSkin, query effective stack data once per game tick.
thread_local! {
    static HELD: std::cell::Cell<Option<(u64, bool, bool, Option<logic::Preview>)>> = const { std::cell::Cell::new(None) };
}

fn preview(host: &dyn ClientHost, full: bool) -> Option<logic::Preview> {
    let tick = host.millis() as u64 / 50;
    let offhand = enabled("food_offhand");
    HELD.with(|cache| {
        if let Some((prev, was_full, off, item)) = cache.get()
            && (prev, was_full, off) == (tick, full, offhand)
        {
            return item;
        }
        let value = held(host, mod_api::Hand::Main, full).or_else(|| {
            if offhand {
                held(host, mod_api::Hand::Off, full)
            } else {
                None
            }
        });
        cache.set(Some((tick, full, offhand, value)));
        value
    })
}

fn survival(host: &dyn ClientHost) -> Option<mod_api::PlayerRef> {
    if crate::mount_hud::hides_saturation()
        || host.hud_layer_bounds("minecraft:player_health").is_none()
        || host.is_paused()
        || !active(host)
    {
        return None;
    }
    let player = host.local_player()?;
    (!player.is_creative(host).unwrap_or(false) && !player.is_spectator(host).unwrap_or(false))
        .then_some(player)
}

pub fn underlay(host: &dyn ClientHost, draw: &mut dyn mod_api::DrawContext) {
    if !enabled("food_exhaustion") {
        return;
    }
    let Some(food) = survival(host).and_then(|p| p.food(host)) else {
        return;
    };
    let width = ((food.exhaustion / 4.).clamp(0., 1.) * 81.).floor();
    if width > 0. {
        let [w, h] = draw.size();
        draw.fill(
            [(w / 2.).floor() + 91. - width, h - 39., width, 9.],
            0x9c675338,
        );
    }
}

fn saturation(draw: &mut dyn mod_api::DrawContext, level: f32, skip: usize, alpha: u32) {
    let [width, height] = draw.size();
    let rise = number("food_lift") as f32 + if enabled("food_above") { 10. } else { 0. };
    for (index, frame) in saturation_icons(level).into_iter().skip(skip) {
        let [ox, oy] = icon_origin(width, height, index);
        for (row, line) in SATURATION[frame].iter().enumerate() {
            for (col, ch) in line.bytes().enumerate() {
                if let Some(argb) = cell_color(ch) {
                    draw.fill(
                        [ox + col as f32, oy + row as f32 - rise, 1., 1.],
                        alpha | (argb & 0xffffff),
                    );
                }
            }
        }
    }
}

pub fn gui_layer_post(host: &dyn ClientHost, event: &mut GuiLayerPostEvent<'_>) {
    let Some(player) = survival(host) else { return };
    let Some(food) = player.food(host) else {
        return;
    };
    let show_sat = host.setting_bool("show_saturation").unwrap_or(true);
    let opacity = number("food_alpha") as u32;
    let draw = &mut *event.draw;
    let [w, h] = draw.size();
    let values = enabled("food_preview");
    let health = enabled("food_health");
    let alpha = logic::pulse(host.millis() as u64 / 50, number("food_flash"));
    if alpha > 0
        && (values || health)
        && let Some(held) = preview(host, food.level >= 20)
    {
        let (next, sat) = held.target(food.level, food.saturation);
        let tint = Some(alpha | 0xffffff);
        if values {
            for i in food.level.clamp(0, 20) / 2..(next + 1) / 2 {
                let half = 2 * i + 1 == next;
                let sprite = match (half, held.rotten) {
                    (false, false) => "minecraft:hud/food_full",
                    (true, false) => "minecraft:hud/food_half",
                    (false, true) => "minecraft:hud/food_full_hunger",
                    (true, true) => "minecraft:hud/food_half_hunger",
                };
                let [x, y] = icon_origin(w, h, i as usize);
                draw.sprite(sprite, [0., 0., 9., 9.], [x, y, 9., 9.], tint);
            }
            if show_sat && sat > food.saturation {
                saturation(
                    draw,
                    sat,
                    (food.saturation / 2.) as usize,
                    ((alpha >> 24) * opacity / 100) << 24,
                );
            }
        }
        if health
            && let Some(snapshot) = host.client_living_snapshot(player.entity())
            && let (Some(current), Some(max)) = (snapshot.health, snapshot.max_health)
            && current > 0.
            && max > current
        {
            let healing = if REGEN.load(std::sync::atomic::Ordering::Relaxed) {
                logic::natural_healing(next, sat, food.exhaustion)
            } else {
                0.
            };
            let target = (current + healing + held.regen).min(max).ceil() as i32;
            let rows = ((max + snapshot.absorption.unwrap_or(0.).ceil()) / 20.).ceil() as i32;
            let spacing = (12 - rows).max(3);
            if target > current.ceil() as i32 {
                for i in current.ceil() as i32 / 2..(target.clamp(0, 2048) + 1) / 2 {
                    let sprite = if i * 2 + 1 == target {
                        "minecraft:hud/heart/half"
                    } else {
                        "minecraft:hud/heart/full"
                    };
                    let x = (w / 2.).floor() - 91. + (i % 10 * 8) as f32;
                    let y = h - 39. - (i / 10 * spacing) as f32;
                    if y < -9. {
                        break;
                    }
                    draw.sprite(sprite, [0., 0., 9., 9.], [x, y, 9., 9.], tint);
                }
            }
        }
    }
    if show_sat {
        saturation(draw, food.saturation, 0, (opacity * 255 / 100) << 24);
    }
}

pub fn item_tooltip(host: &dyn ClientHost, event: &mut ItemTooltipEvent<'_>) {
    if !active(host)
        || !host.setting_bool("show_tooltip").unwrap_or(true)
        || (!enabled("food_tool_always") && !host.modifiers().shift())
    {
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
