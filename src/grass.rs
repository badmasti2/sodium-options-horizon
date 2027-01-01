//! Curved side transitions for LambdaBetterGrass. Horizon continues to
//! handle complete side connections, shading, biome tint and face culling.
use crate::features::enabled;
use mod_api::{BlockAndTintGetter, Direction, FaceSpritePicker, PickedFace, SpritePick};
use std::sync::{
    Arc,
    atomic::{AtomicBool, AtomicU32, Ordering},
};

pub struct Layer {
    pub data: &'static str,
    pub side: &'static str,
    pub top: &'static str,
    pub setting: &'static str,
}

const fn layer(
    data: &'static str,
    side: &'static str,
    top: &'static str,
    setting: &'static str,
) -> Layer {
    Layer {
        data,
        side,
        top,
        setting,
    }
}
pub const LAYERS: [Layer; 8] = [
    layer(
        "grass_block",
        "grass_block_side",
        "grass_block_top",
        "grass_grass",
    ),
    layer(
        "grass_block",
        "grass_block_side_overlay",
        "grass_block_top",
        "grass_grass",
    ),
    layer(
        "snowy_grass_block",
        "grass_block_snow",
        "snow",
        "grass_snow",
    ),
    layer(
        "mycelium",
        "mycelium_side",
        "mycelium_top",
        "grass_mycelium",
    ),
    layer("podzol", "podzol_side", "podzol_top", "grass_podzol"),
    layer("dirt_path", "dirt_path_side", "dirt_path_top", "grass_path"),
    layer(
        "crimson_nylium",
        "crimson_nylium_side",
        "crimson_nylium",
        "grass_nylium",
    ),
    layer(
        "warped_nylium",
        "warped_nylium_side",
        "warped_nylium",
        "grass_nylium",
    ),
];

pub const SHAPES: [&str; 3] = ["blend_up", "blend_up_m", "arch"];

pub fn name(layer: &Layer, shape: usize) -> String {
    format!("block/lbg/{}_{}", layer.side, SHAPES[shape])
}

static FANCY: AtomicBool = AtomicBool::new(false);
static READY: AtomicU32 = AtomicU32::new(0);
pub fn set_fancy(fancy: bool) {
    FANCY.store(fancy, Ordering::Relaxed)
}
pub fn loaded(mask: u32) {
    READY.store(mask, Ordering::Release)
}

pub fn register(event: &mut mod_api::RegisterFaceSpritePickersEvent<'_>) {
    let sprites = LAYERS
        .iter()
        .flat_map(|layer| {
            std::iter::once(format!("minecraft:block/{}", layer.side))
                .chain((0..3).map(|i| format!("sodium_options:{}", name(layer, i))))
        })
        .collect();
    let blocks = [
        "grass_block",
        "mycelium",
        "podzol",
        "dirt_path",
        "crimson_nylium",
        "warped_nylium",
    ]
    .map(|b| format!("minecraft:{b}"))
    .to_vec();
    event.pickers.register(Arc::new(Corners), blocks, sprites)
}

// Positions are relative to the face. A corner connects to a lower
// neighbour or across one level square to the start of a downward step.
fn shape(side: Direction, mut joined: impl FnMut([i32; 3]) -> bool) -> Option<u32> {
    let (dx, dz) = match side {
        Direction::North => (0, -1),
        Direction::South => (0, 1),
        Direction::East => (1, 0),
        Direction::West => (-1, 0),
        _ => return None,
    };
    let mut connects = |sign: i32| {
        let (x, z) = (-dz * sign, dx * sign);
        joined([x, -1, z]) || (joined([x, 0, z]) && joined([x + dx, -1, z + dz]))
    };
    match (connects(-1), connects(1)) {
        (true, true) => Some(3),
        (true, false) => Some(1),
        (false, true) => Some(2),
        _ => None,
    }
}

struct Corners;
impl FaceSpritePicker for Corners {
    fn pick(&self, face: &PickedFace<'_>, level: &dyn BlockAndTintGetter) -> SpritePick {
        if !FANCY.load(Ordering::Relaxed) || face.sprite % 4 != 0 || enabled("grass_simple") {
            return SpritePick::Keep;
        }
        let index = (face.sprite / 4) as usize;
        let Some(layer) = LAYERS.get(index) else {
            return SpritePick::Keep;
        };
        if !enabled(layer.setting) || READY.load(Ordering::Acquire) & (1 << index) == 0 {
            return SpritePick::Keep;
        }
        if index == 2 {
            let kind = face.metadata.name(face.state.block()).unwrap_or("");
            if !enabled(match kind {
                "minecraft:mycelium" => "grass_mycelium",
                "minecraft:podzol" => "grass_podzol",
                _ => "grass_grass",
            }) {
                return SpritePick::Keep;
            }
        }
        let [x, y, z] = face.pos;
        let variant = shape(face.side, |[dx, dy, dz]| {
            let pos = [x + dx, y + dy, z + dz];
            if level.block_state(pos) != *face.state {
                return false;
            }
            // Exclude buried steps, while allowing plants and thin covers.
            let cover = level.block_state([pos[0], pos[1] + 1, pos[2]]);
            let name = face.metadata.name(cover.block()).unwrap_or("");
            matches!(
                name,
                "minecraft:air"
                    | "minecraft:cave_air"
                    | "minecraft:void_air"
                    | "minecraft:short_grass"
                    | "minecraft:tall_grass"
                    | "minecraft:fern"
                    | "minecraft:large_fern"
                    | "minecraft:dead_bush"
                    | "minecraft:leaf_litter"
                    | "minecraft:wildflowers"
                    | "minecraft:pink_petals"
                    | "minecraft:bush"
                    | "minecraft:torch"
                    | "minecraft:dandelion"
                    | "minecraft:poppy"
                    | "minecraft:water"
                    | "minecraft:snow"
            ) || name.ends_with("_carpet")
                || name.ends_with("_sapling")
                || name.ends_with("_tulip")
                || name.ends_with("_mushroom")
        });
        variant.map_or(SpritePick::Keep, |offset| SpritePick::Sprite {
            sprite: face.sprite + offset,
            uv: [0., 0., 1., 1.],
        })
    }
}

/// A scalable default for ordinary packs. An explicit pack mask wins.
/// The second band immediately below the grass is the underlay shadow.
pub fn band(shape: usize, u: f32, v: f32) -> u8 {
    let t = match shape {
        0 => u,
        1 => 1. - u,
        _ => (2. * u - 1.).abs(),
    };
    let edge = if shape == 2 {
        0.33 + 0.67 * t * t
    } else {
        0.19 + 0.81 * t * t
    };
    if v <= edge {
        2
    } else if v <= edge + 0.0625 {
        1
    } else {
        0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mirrored_arch_and_front_steps() {
        for (dir, dx, dz) in [
            (Direction::North, 0, -1),
            (Direction::South, 0, 1),
            (Direction::East, 1, 0),
            (Direction::West, -1, 0),
        ] {
            let (rx, rz) = (-dz, dx);
            assert_eq!(shape(dir, |_| false), None);
            assert_eq!(shape(dir, |p| p == [rx, -1, rz]), Some(2));
            assert_eq!(shape(dir, |p| p == [-rx, -1, -rz]), Some(1));
            assert_eq!(
                shape(dir, |p| p == [rx, 0, rz] || p == [rx + dx, -1, rz + dz]),
                Some(2)
            );
            assert_eq!(
                shape(dir, |p| p == [rx, -1, rz] || p == [-rx, -1, -rz]),
                Some(3)
            );
            assert_eq!(shape(dir, |p| p == [rx, 0, rz]), None);
        }
        assert_eq!(shape(Direction::Up, |_| true), None);
    }

    #[test]
    fn grass_shadows_and_mask_symmetry() {
        for i in 0..16 {
            let t = (i as f32 + 0.5) / 16.;
            assert_eq!(band(0, t, 0.53), band(1, 1. - t, 0.53));
            assert_eq!(band(2, t, 0.53), band(2, 1. - t, 0.53));
        }
        assert_eq!(band(2, 0.5, 0.35), 1);
        assert_eq!(band(2, 0.5, 0.54), 0);
        assert_eq!(band(0, 0.99, 0.65), 2);
    }
}
