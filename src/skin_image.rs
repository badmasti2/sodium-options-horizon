// Built-in textures never visit the profile downloader. Supply its existing
// pixel cache from the active resource pack before Horizon extrudes a model.
fn ensure(game: &crate::game::Game<'_>, location: &str, cache: &str) {
    let Some(name) = location
        .strip_prefix("entity/player/wide/")
        .or_else(|| location.strip_prefix("entity/player/slim/"))
    else {
        return;
    };
    if name.is_empty() || !name.bytes().all(|c| c.is_ascii_lowercase() || c == b'_') {
        return;
    }
    if game.skin_downloads.borrow().image(cache).is_some() {
        return;
    }
    let path = format!("assets/minecraft/textures/{location}.png");
    let Ok(data) = game.pack.source.read_limited(&path, 4 << 20) else {
        return;
    };
    if horizon_client::hud::png_bytes_size(&data) != Some((64, 64)) {
        return;
    }
    if let Ok((64, 64, rgba)) = horizon_client::hud::decode_bytes(&data)
        && rgba.len() == 64 * 64 * 4
    {
        game.skin_downloads
            .borrow_mut()
            .remember_image(cache, &rgba);
    }
}

// Fit the extrusion about the original outer cube. On 66610a2 each
// cap is followed by its constant-UV side faces. The two V edges on
// this nightly can be on the opposite side of their cap.
fn fit(
    mut model: horizon_client::mobs::Part,
    original: &horizon_client::mobs::Part,
    depth: f32,
    mask: u8,
    slim: bool,
    sizes: [i32; 3],
) -> horizon_client::mobs::Part {
    use glam::Vec3;
    use horizon_client::mobs::{LIMBS, Part, skin_layers::OUTER_PARTS};
    fn adjust(part: &mut Part, original: &Part, depth: f32, mask: u8, slim: bool, sizes: [i32; 3]) {
        let name = part.name.as_str();
        let layer = LIMBS
            .iter()
            .find(|l| name == l.half_overlay || name == l.filler_overlay)
            .map_or(name, |l| l.overlay);
        if let Some(index) = OUTER_PARTS.iter().position(|&n| n == layer) {
            if mask & (1 << index) == 0 {
                part.polygons.clone_from(&original.polygons);
                return;
            }
            let pos = |v: &[f32; 5]| Vec3::new(v[0], v[1], v[2]);
            let mut lo = Vec3::splat(f32::INFINITY);
            let mut hi = Vec3::splat(f32::NEG_INFINITY);
            for v in original.polygons.iter().flat_map(|face| &face.vertices) {
                lo = lo.min(pos(v));
                hi = hi.max(pos(v));
            }
            let pivot = (lo + hi) * 0.5;
            let scale = Vec3::from_array(sodium_options::features::voxel_scale(index, slim, sizes));
            let mut cap = Vec3::ZERO;
            let mut inset = Vec3::ZERO;
            for face in &mut part.polygons {
                let normal = Vec3::from_array(face.normal);
                let center = (pos(&face.vertices[0]) + pos(&face.vertices[2])) * 0.5;
                let mut edge = Vec3::ZERO;
                if face.vertices[0][3..] != face.vertices[2][3..] {
                    cap = center;
                    inset = normal * depth;
                } else {
                    let side = (center - cap).dot(normal);
                    if side < 0.0 {
                        edge = normal * (-2.0 * side);
                    }
                }
                for v in &mut face.vertices {
                    let pt = pivot + (pos(v) + edge - inset - pivot) * scale;
                    v[..3].copy_from_slice(&pt.to_array());
                }
            }
        }
        for (child, base) in part.children.iter_mut().zip(&original.children) {
            adjust(child, base, depth, mask, slim, sizes);
        }
    }
    adjust(&mut model, original, depth, mask, slim, sizes);
    model
}

// Skin pixels and models live in Horizon's existing bounded caches.
pub fn model<'a>(
    game: &crate::game::Game<'_>,
    skin: &str,
    slim: bool,
    arm: Option<bool>,
    base: impl FnOnce() -> Option<&'a horizon_client::mobs::Part>,
) -> Option<std::sync::Arc<horizon_client::mobs::Part>> {
    use horizon_client::mobs::skin_layers;
    let parts = [
        "skin_hat",
        "skin_jacket",
        "skin_left",
        "skin_right",
        "skin_legs_l",
        "skin_legs_r",
    ];
    let mask = parts.iter().enumerate().fold(0u8, |mask, (i, name)| {
        mask | ((sodium_options::features::enabled(name) as u8) << i)
    });
    let pct = sodium_options::features::number("skin_depth");
    let depth = skin_layers::DEPTH * pct as f32 / 100.;
    use sodium_options::features::{SKIN_PACK, number};
    use std::borrow::Cow;
    // Downloaded skins already use content-based names. Pack skins reuse a
    // location across reloads, so invalidate both their pixels and geometry.
    let cache = if skin.starts_with("entity/player/") {
        let revision = SKIN_PACK.load(std::sync::atomic::Ordering::Relaxed);
        Cow::Owned(format!("{skin}#p{revision}"))
    } else {
        Cow::Borrowed(skin)
    };
    let sizes = if arm.is_some() {
        [number("skin_hand"); 3]
    } else {
        [
            number("skin_base"),
            number("skin_width"),
            number("skin_head"),
        ]
    };
    let [x, w, h] = sizes;
    let view = arm.map_or(0, |left| if left { 1 } else { 2 });
    let id = format!("{cache}#layers{view}.{mask}.{pct}.{x}.{w}.{h}");
    let key = (id, slim);
    if let Some(model) = game.skin_3d.borrow_mut().get(&key) {
        return Some(model);
    }
    let part = base()?;
    ensure(game, skin, &cache);
    let downloader = game.skin_downloads.borrow();
    let pixels = downloader.image(&cache)?;
    let model = std::sync::Arc::new(
        skin_layers::extrude(part, pixels, skin_layers::SIZE, depth)
            .map(|m| fit(m, part, depth, mask, slim, sizes))
            .unwrap_or_else(|| part.clone()),
    );
    game.skin_3d.borrow_mut().insert(key, model.clone());
    Some(model)
}
