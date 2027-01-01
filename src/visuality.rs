//! Use the client's particle budget, atlas, resource reload and interpolation.
use super::{Game, ItemStack};
use horizon_client::{
    animate_tick::AnimatePick,
    particles::{Particle, ParticleController, ParticleEngine, ParticleLevel, ParticleUpdate},
};
use horizon_core::random::{LegacyRandom, RandomSource};
use sodium_options::features::enabled;
use std::{cell::RefCell, collections::HashMap};

#[derive(Clone, Copy, Debug)]
enum Motion {
    Still(usize),
    Soul,
    Slime,
    Solid,
    Feather,
}

impl ParticleController for Motion {
    fn tick(&mut self, p: &mut Particle, l: &ParticleLevel<'_>) -> ParticleUpdate {
        if !p.advance_age() {
            return ParticleUpdate::default();
        }
        let mut frames = 0;
        match *self {
            Motion::Still(n) => frames = n,
            Motion::Soul => {
                frames = 11;
                for i in 0..3 {
                    p.position[i] += p.velocity[i];
                    p.velocity[i] *= 0.98;
                }
            }
            kind if !p.on_ground => {
                let mut next = p.position;
                let slime = matches!(kind, Motion::Slime);
                if slime {
                    p.velocity[1] -= 0.04;
                }
                for (v, coord) in p.velocity.iter_mut().zip(&mut next) {
                    *coord += *v;
                    *v *= 0.98;
                }
                let [x, y, z] = next.map(|a| a.floor() as i32);
                if p.velocity[1] < 0. && l.facts.get(l.block(x, y, z)).full_collision {
                    p.on_ground = true;
                    p.velocity = [0.; 3];
                    p.position[1] = y as f64 + 1.1;
                } else {
                    p.position = next;
                    if !slime {
                        if p.age == 1 {
                            let r = p.random();
                            p.velocity = [
                                r.next_double() * 0.4 - 0.2,
                                0.3 + roll(r, 11) as f64 * 0.01,
                                r.next_double() * 0.4 - 0.2,
                            ];
                        } else if p.age <= 10 {
                            p.velocity[1] -= 0.05
                                + if matches!(kind, Motion::Solid) {
                                    p.age as f64 / 200.
                                } else {
                                    0.
                                };
                        }
                    }
                }
            }
            _ => {}
        }
        if !matches!(self, Motion::Still(_) | Motion::Soul) && p.age > p.lifetime / 2 {
            p.rgba[3] = 1. - (p.age - p.lifetime / 2) as f32 / p.lifetime as f32;
        }
        ParticleUpdate {
            frame: (frames > 0).then(|| p.age as usize * frames / (p.lifetime as usize + 1)),
            ..Default::default()
        }
    }
}

fn roll(r: &mut LegacyRandom, bound: i32) -> i32 {
    r.next_int_bound(bound).unwrap_or(0)
}
fn spawn(engine: &mut ParticleEngine, name: &str, at: [f64; 3], color: u32) {
    use sodium_options::features::number;
    let rate = number("visual_rate");
    if rate < 100 {
        thread_local! {static RATE: std::cell::Cell<i32>=const{std::cell::Cell::new(0)};}
        let n = RATE.get() + rate;
        RATE.set(n % 100);
        if n < 100 {
            return;
        }
    }
    let motion = match name {
        "sodium_options:charge" => Motion::Still(7),
        "sodium_options:sparkle" => Motion::Still(6),
        "sodium_options:soul" => Motion::Soul,
        n if n.ends_with("slime_blob") => Motion::Slime,
        n if n.ends_with("feather") => Motion::Feather,
        _ => Motion::Solid,
    };
    let Some(mut p) = engine.controlled(name, at, true, motion) else {
        return;
    };
    let r = p.random();
    let (lifetime, scale) = match motion {
        Motion::Still(7) => (8 + roll(r, 4), 1.25),
        Motion::Still(_) => (5 + roll(r, 4), 1.1),
        Motion::Soul => (16 + roll(r, 5), 3. + r.next_float()),
        Motion::Slime => (
            10 + roll(r, 7),
            if name.contains("big_") { 2. } else { 1. } + roll(r, 6) as f32 / 10.,
        ),
        _ => (
            (8. / (r.next_double() * 0.8 + 0.2)) as i32 + 12,
            if matches!(motion, Motion::Feather) {
                0.85
            } else {
                1.1
            } + roll(r, 6) as f32 / 10.,
        ),
    };
    match motion {
        Motion::Soul => {
            p.velocity = [
                r.next_double() * 0.2 - 0.1,
                0.1 + r.next_double() * 0.1,
                r.next_double() * 0.2 - 0.1,
            ]
        }
        Motion::Slime => {
            let frame = roll(r, if name.contains("small_") { 2 } else { 3 });
            p.velocity = [
                r.next_double() * 0.02 - 0.01,
                0.01,
                r.next_double() * 0.02 - 0.01,
            ];
            engine.set_sprite_frame(&mut p, frame as usize);
        }
        Motion::Feather | Motion::Solid => p.velocity[1] = -0.25,
        Motion::Still(_) => p.set_full_bright(enabled("visual_bright")),
    }
    p.scale(scale * number("visual_size") as f32 / 100.);
    p.lifetime = (lifetime * number("visual_life") / 100).max(1);
    let rgb = |s: u32| ((color >> s) & 255) as f32 / 255.;
    p.rgba = [
        rgb(16),
        rgb(8),
        rgb(0),
        number("visual_alpha") as f32 / 100.,
    ];
    engine.push(p);
}

fn is_soul(name: &str) -> bool {
    matches!(name, "minecraft:soul_sand" | "minecraft:soul_soil")
}
fn sparkle(engine: &mut ParticleEngine, at: [f64; 3]) {
    spawn(engine, "sodium_options:sparkle", at, 0xffffff)
}
fn blocks(g: &mut Game<'_>, picks: &[AnimatePick], r: &mut LegacyRandom) {
    let soul = enabled("soul") && enabled("visual_soil");
    let shiny = enabled("shiny_blocks") && enabled("sparkle");
    if !soul && !shiny {
        return;
    }
    let facts = g.res.facts();
    for pick in picks {
        let f = facts.get(pick.state);
        let [x, y, z] = pick.pos;
        if soul
            && is_soul(&f.name)
            && r.next_float() > 0.995
            && facts.is_air(g.world.block(x, y + 1, z))
        {
            spawn(
                &mut g.particles,
                "sodium_options:soul",
                [
                    x as f64 + r.next_double(),
                    y as f64 + 1.1,
                    z as f64 + r.next_double(),
                ],
                0xffffff,
            );
        } else if shiny
            && matches!(
                &*f.name,
                "minecraft:gold_ore"
                    | "minecraft:deepslate_gold_ore"
                    | "minecraft:nether_gold_ore"
                    | "minecraft:diamond_ore"
                    | "minecraft:deepslate_diamond_ore"
                    | "minecraft:emerald_ore"
                    | "minecraft:deepslate_emerald_ore"
                    | "minecraft:amethyst_cluster"
            )
        {
            for face in [
                [0, -1, 0],
                [0, 1, 0],
                [0, 0, -1],
                [0, 0, 1],
                [-1, 0, 0],
                [1, 0, 0],
            ] {
                if r.next_float() <= 0.8
                    || facts
                        .get(g.world.block(x + face[0], y + face[1], z + face[2]))
                        .solid_render
                {
                    continue;
                }
                let at = std::array::from_fn(|i| {
                    pick.pos[i] as f64
                        + if face[i] == 0 {
                            r.next_double()
                        } else {
                            0.5 + 0.5625 * face[i] as f64
                        }
                });
                sparkle(&mut g.particles, at);
            }
        }
    }
}

fn water(g: &mut Game<'_>, r: &mut LegacyRandom, eye: [f64; 3]) {
    use sodium_options::features::number;
    let density = number("water_density");
    let radius = number("water_radius");
    if !enabled("circles")
        || radius == 0
        || density == 0
        || !g.settings.horizon.weather
        || g.weather_levels(1.).0 <= 0.2
    {
        return;
    }
    let world = &g.world;
    let facts = g.res.facts();
    let [cx, cy, cz] = eye.map(|p| p.floor() as i32);
    if &*facts.get(world.block(cx, cy, cz)).name == "minecraft:water" {
        return;
    }
    let sea = super::Dim::sea_level_of_id(g.dim.id());
    let snow = horizon_core::LevelKey::parse(g.dim.id())
        .ok()
        .and_then(horizon_world::level::client_tectonic_snow_start_offset_of);
    let colored = enabled("water_colored");
    let rate = number("visual_rate");
    let scale = |key| f64::from(number(key)) / 100.;
    let (size, life, alpha) = (
        scale("visual_size"),
        scale("visual_life"),
        scale("visual_alpha"),
    );
    for _ in 0..=density / 2 + roll(r, density) {
        if rate < 100 && roll(r, 100) >= rate {
            continue;
        }
        let (x, z) = (
            cx + roll(r, radius) - radius / 2,
            cz + roll(r, radius) - radius / 2,
        );
        let Some(chunk) = world.chunks.get(&(x >> 4, z >> 4)) else {
            continue;
        };
        let y = super::render_tick::motion_blocking_height(world, &g.pack.assets.properties, x, z);
        let f = facts.get(world.block(x, y - 1, z));
        if &*f.name != "minecraft:water"
            || f.fluid_level != 8
            || !facts.is_air(world.block(x, y, z))
        {
            continue;
        }
        let biome = world_biomes!(g).get(chunk.biome(x, y, z));
        if biome.snows_at_with_snow_start_offset(x, y, z, sea, snow) != Some(false) {
            continue;
        }
        // The built-in Polytone path can lay a sprite flat on the surface.
        use horizon_client::particles::{ParticleOptions, polytone::Seed};
        let mut circle = ParticleOptions::named("sodium_options:water_circle");
        let mut seed = Seed::default();
        if colored {
            for (channel, shift) in [("red", 16), ("green", 8), ("blue", 0)] {
                seed.fields.insert(
                    channel.into(),
                    f64::from((biome.water >> shift) & 255u32) / 255.,
                );
            }
        }
        seed.fields
            .insert("size".into(), size * (0.2 + f64::from(roll(r, 11)) / 100.));
        seed.fields.insert(
            "lifetime".into(),
            (life * f64::from(5 + roll(r, 3))).max(1.),
        );
        seed.fields.insert("alpha".into(), alpha);
        seed.fields.insert("custom".into(), alpha);
        circle.polytone_seed = Some(std::sync::Arc::new(seed));
        g.particles.add(
            &circle,
            [
                x as f64 + r.next_double(),
                y as f64 + 0.05,
                z as f64 + r.next_double(),
            ],
            [0.; 3],
        );
    }
}

fn armor(
    engine: &mut ParticleEngine,
    r: &mut LegacyRandom,
    feet: [f64; 3],
    items: [Option<&ItemStack>; 4],
    sneak: bool,
) {
    let mut ys = [0.; 4];
    let mut n = 0;
    for (slot, stack) in items.iter().enumerate() {
        if let Some(s) = stack
            && matches!(
                &*s.item,
                "minecraft:golden_helmet"
                    | "minecraft:golden_chestplate"
                    | "minecraft:golden_leggings"
                    | "minecraft:golden_boots"
                    | "minecraft:diamond_helmet"
                    | "minecraft:diamond_chestplate"
                    | "minecraft:diamond_leggings"
                    | "minecraft:diamond_boots"
            )
        {
            ys[n] = [if sneak { 1.65 } else { 1.85 }, 1.1, 0.65, 0.25][slot];
            n += 1;
        }
    }
    if n > 0 && roll(r, 20 - 2 * n as i32) == 0 {
        let y = ys[roll(r, n as i32) as usize];
        sparkle(
            engine,
            [
                feet[0] + r.next_double() - 0.5,
                feet[1] + y + r.next_double() * 0.4 - 0.2,
                feet[2] + r.next_double() - 0.5,
            ],
        );
    }
}

#[derive(Default)]
struct Seen {
    tick: i64,
    ground: bool,
    hurt: i32,
    last_hit: Option<i64>,
}
thread_local! {static MOBS:RefCell<HashMap<u32,Seen>>=RefCell::new(HashMap::new());}
fn entities(g: &mut Game<'_>, r: &mut LegacyRandom, eye: [f64; 3]) {
    let tick = g.world.game_time;
    let glint = enabled("shiny_armor") && enabled("sparkle");
    let soul = enabled("soul") && enabled("visual_trails");
    let range2 = (sodium_options::features::number("visual_range") as f64).powi(2);
    let charge = enabled("charge");
    let hit = enabled("hit_particles");
    let slime = enabled("slime");
    let runner = |feet: [f64; 3], particles: &mut ParticleEngine, r: &mut LegacyRandom| {
        if roll(r, 5) == 0 {
            let [x, y, z] = feet;
            let state = g
                .world
                .block(x.floor() as i32, (y - 0.2).floor() as i32, z.floor() as i32);
            if is_soul(&g.res.facts().get(state).name) {
                spawn(particles, "sodium_options:soul", [x, y + 0.1, z], 0xffffff);
            }
        }
    };
    if let Some(p) = g.player.as_ref()
        && !p.spectator
        && !p.health.dead_or_dying()
    {
        let feet = [p.position.x, p.position.y, p.position.z];
        if glint && !g.camera_type.is_first_person() {
            armor(
                &mut g.particles,
                r,
                feet,
                std::array::from_fn(|i| g.armor[i].as_ref()),
                p.pose == horizon_client::pose::Pose::Crouching,
            );
        }
        if soul && p.sprinting && !p.flying {
            runner(feet, &mut g.particles, r);
        }
    }
    MOBS.with_borrow_mut(|seen| {
        for m in g.mobs.iter() {
            if m.removed || !m.alive() || m.extra.spectator {
                continue;
            }
            let pos = m.presentation_pose().current();
            let (x, y, z) = (pos.x, pos.y, pos.z);
            if (x - eye[0]).powi(2) + (y - eye[1]).powi(2) + (z - eye[2]).powi(2) > range2 {
                continue;
            }
            let kind = &*m.kind.id;
            if soul && m.extra.sprinting && !m.extra.crouching {
                runner([x, y, z], &mut g.particles, r);
            }
            if glint && !(kind == "minecraft:zombie" && m.is_baby()) && !m.is_invisible() {
                armor(
                    &mut g.particles,
                    r,
                    [x, y, z],
                    std::array::from_fn(|i| m.extra.equipment[5 - i].as_ref()),
                    m.extra.crouching,
                );
            }
            if charge && kind == "minecraft:creeper" && m.extra.charged && roll(r, 20) == 0 {
                spawn(
                    &mut g.particles,
                    "sodium_options:charge",
                    [
                        x + r.next_double() * 2. - 1.,
                        y + 1. + r.next_double(),
                        z + r.next_double() * 2. - 1.,
                    ],
                    0xffffff,
                );
            }
            let sprite = match kind {
                "minecraft:slime" if slime => "",
                "minecraft:skeleton" | "minecraft:skeleton_horse" | "minecraft:stray" if hit => {
                    "sodium_options:bone"
                }
                "minecraft:wither_skeleton" if hit => "sodium_options:wither_bone",
                "minecraft:villager" | "minecraft:zombie_villager" if hit => {
                    "sodium_options:emerald"
                }
                "minecraft:chicken" if hit => {
                    match horizon_client::mobs::finalize::variant_name(m.species(), m.extra.variant)
                    {
                        "minecraft:cold" | "cold" => "sodium_options:cold_feather",
                        "minecraft:warm" | "warm" => "sodium_options:warm_feather",
                        _ => "sodium_options:feather",
                    }
                }
                _ => continue,
            };
            let previous = seen.entry(m.id).or_insert_with(|| Seen {
                ground: m.on_ground,
                ..Default::default()
            });
            if sprite.is_empty() {
                if m.on_ground && !previous.ground {
                    let size = (m.extra.size as i32).clamp(1, 16);
                    let blob = match size {
                        1 => "sodium_options:small_slime_blob",
                        2 => "sodium_options:medium_slime_blob",
                        _ => "sodium_options:big_slime_blob",
                    };
                    for _ in 0..size * 8 {
                        let a = r.next_double() * std::f64::consts::TAU;
                        let radius = (0.5 + r.next_double() * 0.5) * size as f64 * 0.5;
                        spawn(
                            &mut g.particles,
                            blob,
                            [x + a.sin() * radius, y + 0.02, z + a.cos() * radius],
                            8978297,
                        );
                    }
                }
            } else if m.hurt_time as i32 > previous.hurt
                && previous.last_hit.is_none_or(|t| tick - t >= 10 || tick < t)
            {
                previous.last_hit = Some(tick);
                let (_, height, _) = m.dims();
                let max = ((height + 0.5).floor().max(1.) * 10.) as i32;
                for _ in 0..=roll(r, 3) {
                    spawn(
                        &mut g.particles,
                        sprite,
                        [x, y + 0.2 + roll(r, max) as f64 / 10., z],
                        0xffffff,
                    );
                }
            }
            previous.tick = tick;
            previous.hurt = m.hurt_time as i32;
            previous.ground = m.on_ground;
        }
        seen.retain(|_, value| value.tick == tick);
    });
}
pub fn tick(g: &mut Game<'_>, picks: &[AnimatePick]) {
    if !enabled("visuality") || g.settings.particles >= 2 {
        return;
    }
    let Some(eye) = g.eye_position() else { return };
    let mut r = LegacyRandom::new(
        g.world
            .game_time
            .wrapping_mul(312_987_231)
            .wrapping_add(131),
    );
    blocks(g, picks, &mut r);
    entities(g, &mut r, eye);
    water(g, &mut r, eye);
}
