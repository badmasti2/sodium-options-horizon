// Animate only rendered faces. Never change a block, its light, hit box or tick.
use super::Game;
use glam::{DVec3, Quat, Vec3};
use horizon_client::mesher::{SectionMesh, TerrainVertex};
use horizon_client_render::render_geometry::Vertex;
use horizon_core::position::BlockPos;
use horizon_world::registry::BlockStateId;
use sodium_options::features::{enabled, number};
use std::cell::RefCell;
use std::f32::consts::FRAC_PI_2;
type Section = (i32, i32, i32);

#[derive(Clone, Copy)]
enum Shape {
    Hinge { pivot: Vec3, axis: Vec3 },
    Gate(Vec3),
    Lever { normal: Vec3, axis: Vec3 },
    Button(Vec3),
    Repeater(Vec3),
    Contents(f32),
    Dripleaf(Vec3),
    Campfire,
    PortalEye,
}
struct Swing {
    pos: [i32; 3],
    section: Section,
    base: BlockStateId,
    curve: &'static str,
    source: BlockStateId,
    target: BlockStateId,
    shape: Shape,
    feature: &'static str,
    start: Option<f64>,
    from: f32,
    to: f32,
    ticks: f32,
    current: f32,
    visible: bool,
    upload: Option<bool>,
    restoring: bool,
    created: i64,
    faces: Vec<(u16, [Vec3; 4])>,
}
thread_local! {
    static SWINGS: RefCell<Vec<Swing>> = const { RefCell::new(Vec::new()) };
}

fn swing(game: &Game<'_>, pos: [i32; 3], old: BlockStateId, new: BlockStateId) -> Option<Swing> {
    let registry = &game.pack.assets.registry;
    let before = registry.state(old)?;
    let state = registry.state(new)?;
    if old == new {
        return None;
    }
    let attr = |k: &str| state.properties.get(k).map(String::as_str).unwrap_or("");
    let name = state.name.strip_prefix("minecraft:")?;
    let previous = before.name.strip_prefix("minecraft:")?;
    let mut base = new;
    let mut from = 0.;
    let mut to = 1.;
    let (feature, speed, curve, duration, shape) = match name {
        "water_cauldron" | "powder_snow_cauldron" | "lava_cauldron" | "cauldron" | "composter" => {
            let compost = name == "composter";
            let surface = |block: &str, level: Option<&String>| -> Option<f32> {
                let value = || level?.parse::<u8>().ok().map(f32::from);
                Some(
                    match block {
                        "composter" if compost => (value()? * 2. + 1.).min(15.),
                        "cauldron" if !compost => 4.,
                        "lava_cauldron" if !compost => 15.,
                        "water_cauldron" | "powder_snow_cauldron" if !compost => 6. + value()? * 3.,
                        _ => return None,
                    } / 16.,
                )
            };
            from = surface(previous, before.properties.get("level"))?;
            to = surface(name, state.properties.get("level"))?;
            if from == to {
                return None;
            }
            // On emptying, the new state has no surface to draw.
            let height = if name == "cauldron" || (compost && attr("level") == "0") {
                base = old;
                from
            } else {
                to
            };
            if compost {
                (
                    "world_composters",
                    "composter_speed",
                    "composter_curve",
                    10.,
                    Shape::Contents(height),
                )
            } else {
                (
                    "world_cauldrons",
                    "cauldron_speed",
                    "cauldron_curve",
                    10.,
                    Shape::Contents(height),
                )
            }
        }
        _ if name != previous => return None,
        "big_dripleaf" => {
            let tilt = |s: &str| match s {
                "partial" => 0.25,
                "full" => 0.5,
                _ => 0.,
            };
            from = tilt(before.properties.get("tilt")?);
            to = tilt(attr("tilt"));
            if from == to {
                return None;
            }
            base = game.with_props(new, &[("tilt", "none")])?;
            (
                "world_dripleaves",
                "dripleaf_speed",
                "dripleaf_curve",
                10.,
                Shape::Dripleaf(facing(attr("facing"))?),
            )
        }
        "campfire" | "soul_campfire" => {
            if before.properties.get("lit") == state.properties.get("lit") {
                return None;
            }
            if attr("lit") != "true" {
                base = old;
                (from, to) = (1., 0.);
            }
            // Java uses a fixed overshoot on ignition and a quintic fall on extinction.
            (
                "world_campfires",
                "campfire_speed",
                "",
                15.,
                Shape::Campfire,
            )
        }
        "end_portal_frame" => {
            if before.properties.get("eye")?.as_str() != "false" || attr("eye") != "true" {
                return None;
            }
            (
                "world_portal_frames",
                "portal_frame_speed",
                "portal_frame_curve",
                10.,
                Shape::PortalEye,
            )
        }
        "repeater" => {
            from = (before.properties.get("delay")?.parse::<f32>().ok()? - 1.) / 3.;
            to = (attr("delay").parse::<f32>().ok()? - 1.) / 3.;
            if from == to {
                return None;
            }
            base = game.with_props(new, &[("delay", "1")])?;
            (
                "world_repeaters",
                "repeater_speed",
                "repeater_curve",
                10.,
                Shape::Repeater(facing(attr("facing"))?),
            )
        }
        _ if name == "lever" || name.ends_with("_button") => {
            if before.properties.get("powered") == state.properties.get("powered") {
                return None;
            }
            let dir = facing(attr("facing"))?;
            let normal = match attr("face") {
                "floor" => Vec3::Y,
                "ceiling" => Vec3::NEG_Y,
                "wall" => dir,
                _ => return None,
            };
            base = game.with_props(new, &[("powered", "false")])?;
            if attr("powered") != "true" {
                (from, to) = (1., 0.);
            }
            if name == "lever" {
                let axis = Vec3::Y.cross(dir) * if normal == Vec3::NEG_Y { -1. } else { 1. };
                (
                    "world_levers",
                    "lever_speed",
                    "lever_curve",
                    5.,
                    Shape::Lever { normal, axis },
                )
            } else {
                (
                    "world_buttons",
                    "button_speed",
                    "button_curve",
                    3.,
                    Shape::Button(normal),
                )
            }
        }
        n if n.ends_with("_door") || n.ends_with("_trapdoor") || n.ends_with("_fence_gate") => {
            if before.properties.get("open") == state.properties.get("open") {
                return None;
            }
            if before.properties.get("powered") != state.properties.get("powered")
                && !enabled(if n.ends_with("_fence_gate") {
                    "gate_redstone"
                } else if n.ends_with("_trapdoor") {
                    "trapdoor_redstone"
                } else {
                    "door_redstone"
                })
            {
                return None;
            }
            let dir = facing(attr("facing"))?;
            base = game.with_props(new, &[("open", "false")])?;
            if attr("open") != "true" {
                (from, to) = (1., 0.);
            }
            if n.ends_with("_fence_gate") {
                (
                    "world_gates",
                    "gate_speed",
                    "gate_curve",
                    10.,
                    Shape::Gate(dir),
                )
            } else if n.ends_with("_trapdoor") {
                (
                    "world_trapdoors",
                    "trapdoor_speed",
                    "trapdoor_curve",
                    10.,
                    hinge(dir, true, attr("half") == "top"),
                )
            } else {
                (
                    "world_doors",
                    "door_speed",
                    "world_curve",
                    10.,
                    hinge(dir, false, attr("hinge") == "right"),
                )
            }
        }
        _ => return None,
    };
    if !enabled(feature) {
        return None;
    }
    let section = game.section_of(pos)?;
    let seed = BlockPos::new(pos[0], pos[1], pos[2]);
    let offset = Vec3::from(pos.map(|c| (c & 15) as f32));
    let mut faces = Vec::new();
    for (_, model) in game
        .pack
        .render
        .model_catalog
        .collect_seeded(new, horizon_core::random::position_seed(seed))
        .ok()?
    {
        for face in &model.faces {
            faces.push((
                face.layer as u16,
                face.quad.positions.map(|p| offset + Vec3::from(p)),
            ));
        }
    }
    if faces.is_empty() {
        return None;
    }
    Some(Swing {
        pos,
        section,
        base,
        curve,
        source: old,
        target: new,
        shape,
        feature,
        from,
        to,
        ticks: duration * 100. / number(speed).clamp(50, 400) as f32,
        start: None,
        current: from,
        visible: false,
        upload: None,
        restoring: false,
        created: game.world.game_time,
        faces,
    })
}

pub fn observe(game: &mut Game<'_>) {
    SWINGS.with_borrow_mut(|active| {
        let on = enabled("world_animations") && game.renderer.is_some() && game.title.is_none();
        if active.is_empty() && (!on || game.world.light_edits.is_empty()) {
            return;
        }
        let now = game.world.game_time;
        if on
            && game.world.light_edits.len() <= 128
            && let Some(player) = &game.player
        {
            let eye = DVec3::new(player.position.x, player.position.y, player.position.z);
            let range = f64::from(number("world_distance")).powi(2);
            for &((x, y, z), old, new) in &game.world.light_edits {
                let pos = [x, y, z];
                if old == 0
                    || new == 0
                    || new == old
                    || game.world.block(x, y, z).0 != new
                    || DVec3::from(pos.map(f64::from)).distance_squared(eye) > range
                {
                    continue;
                }
                if let Some(mut next) = swing(game, pos, BlockStateId(old), BlockStateId(new)) {
                    if let Some(last) = active.iter_mut().find(|m| m.pos == pos) {
                        if last.target == next.target {
                            continue;
                        }
                        // Reverse from the actual rendered angle, including mid-swing.
                        if last.feature == next.feature {
                            let distance = (next.to - next.from).abs();
                            next.current = last.current;
                            next.from = last.current;
                            next.ticks *= ((next.to - next.from).abs() / distance).clamp(0.05, 1.);
                            next.visible = last.visible;
                            next.upload = last.upload;
                        }
                        *last = next;
                    } else if active.len() < 32 {
                        active.push(next);
                    }
                }
            }
        }
        active.retain_mut(|m| {
            let [x, y, z] = m.pos;
            if now < m.created || !game.world.chunks.contains_key(&(x >> 4, z >> 4)) {
                return false;
            }
            if m.restoring {
                return m.visible || m.upload.is_some();
            }
            let live = game.world.block(x, y, z);
            // A power or waterlogging change may swap the model mid-motion.
            // Keep the clock and angle when the moving part has the same target.
            if live != m.target
                && on
                && let Some(fresh) = swing(game, m.pos, m.source, live)
                && fresh.feature == m.feature
                && fresh.to == m.to
            {
                m.base = fresh.base;
                m.target = live;
                m.shape = fresh.shape;
                m.faces = fresh.faces;
            }
            if !on
                || live != m.target
                || !enabled(m.feature)
                || m.current == m.to
                || now.saturating_sub(m.created) > 50
            {
                if !m.visible && m.upload.is_none() {
                    return false;
                }
                m.restoring = true;
                game.world.dirty_sections.insert(m.section);
            }
            true
        });
    });
}

// A section may be deferred by the upload budget. Keep the previous visual until
// its replacement is on the GPU. Keep vertex counts, other blocks and fluids intact.
pub fn prepare(uploads: &mut [(Section, SectionMesh)]) {
    SWINGS.with_borrow_mut(|active| {
        if active.is_empty() {
            return;
        }
        for (key, mesh) in uploads {
            if mesh.deferred {
                continue;
            }
            for m in active.iter_mut().filter(|m| m.section == *key) {
                if m.restoring {
                    m.upload = Some(false);
                    continue;
                }
                let solid = hide(&mut mesh.solid, m);
                let glass = hide(&mut mesh.translucent, m);
                // Use Horizon's vertex upload path only while this section is animated.
                if solid {
                    mesh.packed.clear();
                    mesh.narrow = false;
                    mesh.narrow_sourced = false;
                }
                if glass {
                    mesh.translucent_packed.clear();
                }
                m.upload = Some(solid || glass);
            }
        }
    });
}
fn hide(vertices: &mut [TerrainVertex], m: &Swing) -> bool {
    let mut masked = false;
    let cell = Vec3::from(m.pos.map(|c| (c & 15) as f32));
    // Flames reach one pixel above a block. Exact face matching below still
    // protects neighbouring geometry which shares the same sprite.
    let extent = if matches!(m.shape, Shape::Campfire) {
        0.57
    } else {
        0.51
    };
    for quad in vertices.chunks_exact_mut(4) {
        let first = Vec3::from(quad[0].pos);
        if (first - cell - Vec3::splat(0.5)).abs().max_element() > extent {
            continue;
        }
        let layer = quad[0].layer & 0x7fff;
        if m.faces.iter().any(|(l, points)| {
            *l == layer
                && quad.iter().all(|v| {
                    points
                        .iter()
                        .any(|p| p.distance_squared(Vec3::from(v.pos)) < 1e-7)
                })
        }) {
            for v in &mut quad[1..] {
                v.pos = first.to_array();
            }
            masked = true;
        }
    }
    masked
}

pub fn render(game: &Game<'_>, camera: DVec3, alpha: f64, out: &mut Vec<Vertex>) {
    SWINGS.with_borrow_mut(|active| {
        if active.is_empty() {
            return;
        }
        let first = out.len();
        for m in active {
            let [x, y, z] = m.pos;
            // Only the replacement upload ends our ownership of a masked cell.
            // A live block change can arrive a frame before the next mesh.
            if !game.section_upload_pending(m.section)
                && let Some(shown) = m.upload.take()
            {
                m.visible = shown;
            }
            if !m.visible {
                continue;
            }
            let now = game.world.game_time as f64 + alpha;
            let t = ((now - *m.start.get_or_insert(now)) as f32 / m.ticks).clamp(0., 1.);
            m.current = if t >= 1. || m.restoring {
                m.to
            } else {
                let progress = match m.shape {
                    Shape::Campfire if m.to > 0. => {
                        1. + (t - 1.).powi(2) * (2.70158 * (t - 1.) + 1.70158)
                    }
                    Shape::Campfire => ease(t, 0),
                    _ => ease(t, number(m.curve)),
                };
                m.from + (m.to - m.from) * progress
            };
            let pos = BlockPos::new(x, y, z);
            let offset = DVec3::from(m.pos.map(f64::from)) - camera;
            let start = out.len();
            game.mark_motion(start, super::motion_at(Game::MOTION_MOVING_BLOCK, m.pos));
            if m.current == m.to {
                game.moving_block_vertices(m.target, pos, offset, out);
                continue;
            }
            game.moving_block_vertices(m.base, pos, offset, out);
            let amount = m.current;
            let origin = offset.as_vec3();
            let light =
                horizon_client::block_entity_render::vertex_light(game.world.light(x, y, z));
            match m.shape {
                Shape::Hinge { pivot, axis } => {
                    rotate(&mut out[start..], origin + pivot, axis, amount, light);
                }
                Shape::Button(normal) => {
                    for v in &mut out[start..] {
                        v.pos = (Vec3::from(v.pos) - normal * (amount / 16.)).to_array();
                    }
                }
                Shape::Lever { normal, axis } => {
                    let center = origin + Vec3::splat(0.5);
                    let pivot = center - normal * (7. / 16.);
                    for quad in out[start..].chunks_exact_mut(4) {
                        // The housing occupies just the three pixels above its mounting face.
                        if quad
                            .iter()
                            .any(|v| (Vec3::from(v.pos) - center).dot(normal) > -5. / 16.)
                        {
                            rotate(quad, pivot, axis, amount, light);
                        }
                    }
                }
                Shape::Repeater(dir) => {
                    let center = origin + Vec3::splat(0.5);
                    for quad in out[start..].chunks_exact_mut(4) {
                        let offset = quad
                            .iter()
                            .map(|v| Vec3::from(v.pos) - center)
                            .sum::<Vec3>()
                            * 0.25;
                        // Move the central torch or lock bar. The fixed torch sits five pixels away.
                        if offset.y > -0.375 && offset.dot(dir).abs() < 0.16 {
                            for v in quad {
                                v.pos = (Vec3::from(v.pos) + dir * (amount * 6. / 16.)).to_array();
                            }
                        }
                    }
                }
                Shape::Contents(height) => {
                    for quad in out[start..].chunks_exact_mut(4) {
                        if quad
                            .iter()
                            .all(|v| (v.pos[1] - origin.y - height).abs() < 0.0001)
                        {
                            for v in quad {
                                v.pos[1] += amount - height;
                            }
                        }
                    }
                }
                Shape::Dripleaf(dir) => {
                    let pivot = origin + Vec3::new(0.5, 15. / 16., 0.5) - 0.5 * dir;
                    for quad in out[start..].chunks_exact_mut(4) {
                        // Only the stem extends to the block floor on the untilted model.
                        if quad.iter().all(|v| v.pos[1] > origin.y + 0.5) {
                            rotate(quad, pivot, Vec3::Y.cross(dir), amount, light);
                        }
                    }
                }
                Shape::Campfire => {
                    let pivot = origin + Vec3::new(0.5, 1. / 16., 0.5);
                    let width = amount.clamp(0., 1.);
                    let scale = Vec3::new(width, amount.max(0.), width);
                    for quad in out[start..].chunks_exact_mut(4) {
                        if quad.iter().any(|v| v.pos[1] > origin.y + 0.9) {
                            for v in quad {
                                v.pos = (pivot + (Vec3::from(v.pos) - pivot) * scale).to_array();
                            }
                        }
                    }
                }
                Shape::PortalEye => {
                    for quad in out[start..].chunks_exact_mut(4) {
                        if quad.iter().any(|v| v.pos[1] > origin.y + 13.5 / 16.) {
                            for v in quad {
                                v.pos[1] += (1. - amount) * 0.25;
                            }
                        }
                    }
                }
                Shape::Gate(dir) => {
                    let side = Vec3::Y.cross(dir);
                    let center = origin + Vec3::splat(0.5);
                    for quad in out[start..].chunks_exact_mut(4) {
                        let across = quad
                            .iter()
                            .map(|v| (Vec3::from(v.pos) - center).dot(side))
                            .sum::<f32>()
                            * 0.25;
                        let height = quad
                            .iter()
                            .map(|v| v.pos[1])
                            .fold(f32::NEG_INFINITY, f32::max)
                            - quad.iter().map(|v| v.pos[1]).fold(f32::INFINITY, f32::min);
                        if across.abs() > 0.375 || (across.abs() >= 0.375 && height > 0.5) {
                            continue;
                        }
                        let sign = across.signum();
                        rotate(
                            quad,
                            center + side * (7. / 16.) * sign,
                            Vec3::Y * sign,
                            amount,
                            light,
                        );
                    }
                }
            }
        }
        if out.len() != first {
            game.lit_block_entity(first..out.len());
            game.mark_motion(out.len(), 0);
        }
    });
}
fn ease(t: f32, curve: i32) -> f32 {
    let t = t.clamp(0., 1.);
    match curve {
        1 => 1. - ((t - 1.).powi(2) * (2.70158 * (t - 1.) + 1.70158)).abs(),
        2 => t,
        _ => 1. - (1. - t).powi(5),
    }
}

fn facing(dir: &str) -> Option<Vec3> {
    Some(match dir {
        "north" => Vec3::NEG_Z,
        "south" => Vec3::Z,
        "east" => Vec3::X,
        "west" => Vec3::NEG_X,
        _ => return None,
    })
}

fn hinge(dir: Vec3, trap: bool, reverse: bool) -> Shape {
    let s = if reverse { -1. } else { 1. };
    let (side, axis) = if trap {
        (-Vec3::Y, dir.cross(Vec3::Y))
    } else {
        (Vec3::Y.cross(dir), Vec3::Y)
    };
    let pivot = Vec3::splat(0.5) + (side * s - dir) * (6.5 / 16.);
    Shape::Hinge {
        pivot,
        axis: axis * s,
    }
}

fn rotate(mesh: &mut [Vertex], pivot: Vec3, axis: Vec3, amount: f32, light: u32) {
    use super::native_scene::{face_shade, shaded};
    let rotation = Quat::from_axis_angle(axis, amount * FRAC_PI_2);
    for q in mesh.chunks_exact_mut(4) {
        let [a, b, c] = [0, 1, 2].map(|i| Vec3::from(q[i].pos));
        let normal = (b - a).cross(c - a).normalize_or_zero();
        let gain = face_shade(rotation * normal) / face_shade(normal).max(0.5);
        for v in q {
            v.pos = (pivot + rotation * (Vec3::from(v.pos) - pivot)).to_array();
            if normal != Vec3::ZERO {
                v.color = shaded(v.color, gain);
            }
            // A surface lifted away from a solid neighbour now sees the moving block's light.
            v.light = (v.light & 0xff).max(light & 0xff) | (v.light & 0xff00).max(light & 0xff00);
        }
    }
}
