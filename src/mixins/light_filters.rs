fn light_filters(game: &mut Game<'_>, camera: DVec3, alpha: f64) -> std::ops::ControlFlow<()> {
    use sodium_options::features::{enabled, number};
    use std::ops::ControlFlow::{Break, Continue};
    if !game.settings.extras.dynamic_lights {
        return Continue(());
    }
    let own = enabled("dynamic_self");
    let entities = enabled("dynamic_entities");
    let wet = enabled("dynamic_water");
    let tnt = if entities && !game.tnts.is_empty() {
        number("dynamic_tnt")
    } else {
        0
    };
    let creeper = if entities {
        number("dynamic_creeper")
    } else {
        0
    };
    let items = enabled("dynamic_item");
    let fire = enabled("dynamic_fire");
    let strength = number("dynamic_level") as u32;
    let cap = number("dynamic_limit") as u32;
    let range = number("dynamic_distance");
    if own
        && entities
        && !wet
        && tnt == 0
        && creeper == 0
        && items
        && fire
        && strength == 100
        && cap == 15
        && range == 128
    {
        return Continue(());
    }
    let mut lights = std::mem::take(&mut game.dynamic_lights);
    // The first native entry is the local player, including a level-zero
    // placeholder. Spectators have no first entry. Keep Horizon's own cap.
    let local = usize::from(game.player.as_ref().is_some_and(|p| !p.spectator));
    let base = game
        .dynamic_light_sources(alpha)
        .skip(if own { 0 } else { local })
        .take(if entities {
            usize::MAX
        } else if own {
            local
        } else {
            0
        })
        .filter_map(|(source, item)| {
            if source.level == 0 || (item.is_some() && !items) || (item.is_none() && !fire) {
                return None;
            }
            if wet
                && matches!(
                    item,
                    Some(
                        "minecraft:torch"
                            | "minecraft:soul_torch"
                            | "minecraft:redstone_torch"
                            | "minecraft:campfire"
                            | "minecraft:soul_campfire"
                    )
                )
            {
                let pos = source.at.floor().as_ivec3();
                if game
                    .res
                    .facts()
                    .get(game.world.block(pos.x, pos.y, pos.z))
                    .fluid
                    == horizon_client::blocks::Fluid::Water
                {
                    return None;
                }
            }
            Some(source)
        });
    let primed = game
        .tnts
        .iter()
        .take(if tnt > 0 { usize::MAX } else { 0 })
        .map(|t| {
            let p = t.previous.lerp(t.position, alpha);
            let level = if tnt == 2 && t.fuse.rem_euclid(10) >= 5 {
                6
            } else {
                15
            };
            Source {
                at: DVec3::new(p.x, p.y + 0.49, p.z),
                level,
            }
        });
    let swelling = game
        .mobs
        .iter()
        .take(if creeper > 0 { usize::MAX } else { 0 })
        .filter_map(|m| {
            if m.removed || m.kind.id.as_str() != "minecraft:creeper" {
                return None;
            }
            let swell = horizon_client::mobs::render::creeper_swelling(m, alpha as f32);
            if swell <= 0. {
                return None;
            }
            let level = if creeper == 2 {
                ((swell * 15.).ceil() as u8).clamp(1, 15)
            } else {
                15
            };
            let p = m.render_pose(alpha as f32).origin(DVec3::ZERO);
            Some(Source {
                at: DVec3::new(p.x, p.y + 0.8, p.z),
                level,
            })
        });
    let sources = base.chain(primed).chain(swelling).filter_map(|mut src| {
        if range < 128 && src.at.distance_squared(camera) > (range * range) as f64 {
            return None;
        }
        src.level = ((u32::from(src.level) * strength + 50) / 100).min(cap) as u8;
        (src.level > 0).then_some(src)
    });
    dynamic_light::select_iter(sources, camera, &mut lights);
    game.dynamic_lights = lights;
    Break(())
}
