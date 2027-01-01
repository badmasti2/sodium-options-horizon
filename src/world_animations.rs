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
}
struct Swing {
    pos: [i32; 3],
    section: Section,
    closed: BlockStateId,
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
    let registry = game.pack.assets.registry;
    let before = registry.state(old)?;
    let state = registry.state(new)?;
    if before.name != state.name || before.properties.get("open") == state.properties.get("open") {
        return None;
    }
    let attr = |k: &str| state.properties.get(k).map(String::as_str).unwrap_or("");
    let (feature, speed) = match state.name.strip_prefix("minecraft:")? {
        n if n.ends_with("_trapdoor") => ("world_trapdoors", "trapdoor_speed"),
        n if n.ends_with("_door") => ("world_doors", "door_speed"),
        n if n.ends_with("_fence_gate") => ("world_gates", "gate_speed"),
        _ => return None,
    };
    if !enabled(feature) {
        return None;
    }
    let dir = facing(attr("facing"))?;
    let shape = match feature {
        "world_gates" => Shape::Gate(dir),
        "world_trapdoors" => hinge(dir, true, attr("half") == "top"),
        _ => hinge(dir, false, attr("hinge") == "right"),
    };
    let closed = game.with_props(new, &[("open", "false")])?;
    let to = if attr("open") == "true" { 1. } else { 0. };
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
        closed,
        target: new,
        shape,
        feature,
        from: 1. - to,
        to,
        ticks: 1000. / number(speed).clamp(50, 400) as f32,
        start: None,
        current: 1. - to,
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
                        next.current = last.current;
                        next.from = last.current;
                        next.ticks *= (next.to - next.from).abs().max(0.05);
                        next.visible = last.visible;
                        *last = next;
                    } else if active.len() < 32 {
                        active.push(next);
                    }
                }
            }
        }
        active.retain_mut(|m| {
            let [x, y, z] = m.pos;
            if game.world.block(x, y, z) != m.target || now < m.created {
                return false;
            }
            if m.restoring {
                return m.visible || m.upload.is_some();
            }
            if !on || !enabled(m.feature) || m.current == m.to || now.saturating_sub(m.created) > 50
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
    for quad in vertices.chunks_exact_mut(4) {
        let first = Vec3::from(quad[0].pos);
        if (first - cell - Vec3::splat(0.5)).abs().max_element() > 0.501 {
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
            if game.world.block(x, y, z) != m.target {
                continue;
            }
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
                m.from + (m.to - m.from) * ease(t, number("world_curve"))
            };
            let pos = BlockPos::new(x, y, z);
            let offset = DVec3::from(m.pos.map(f64::from)) - camera;
            let start = out.len();
            game.mark_motion(start, super::motion_at(Game::MOTION_MOVING_BLOCK, m.pos));
            if m.current == m.to {
                game.moving_block_vertices(m.target, pos, offset, out);
                continue;
            }
            game.moving_block_vertices(m.closed, pos, offset, out);
            let amount = m.current;
            let origin = offset.as_vec3();
            let light =
                horizon_client::block_entity_render::vertex_light(game.world.light(x, y, z));
            match m.shape {
                Shape::Hinge { pivot, axis } => {
                    rotate(&mut out[start..], origin + pivot, axis, amount, light);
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
