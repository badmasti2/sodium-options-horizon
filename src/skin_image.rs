// Built-in textures never visit the profile downloader. Supply its existing
// pixel cache from the active resource pack before Horizon extrudes a model.
fn ensure(game: &crate::game::Game<'_>, location: &str) {
    if !game.settings.extras.three_d_skin_layers {
        return;
    }
    let Some(name) = location
        .strip_prefix("entity/player/wide/")
        .or_else(|| location.strip_prefix("entity/player/slim/"))
    else {
        return;
    };
    if name.is_empty() || !name.bytes().all(|c| c.is_ascii_lowercase() || c == b'_') {
        return;
    }
    if game.skin_downloads.borrow().image(location).is_some() {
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
            .remember_image(location, &rgba);
    }
}

// Fit the cached extrusion to the original outer cube. In ee172b7 each
// cap is followed by its constant-UV side faces. The two V edges on
// this nightly can be on the opposite side of their cap.
fn fit(mut model: horizon_client::mobs::Part) -> horizon_client::mobs::Part {
    use glam::Vec3;
    use horizon_client::mobs::{
        LIMBS, Part,
        skin_layers::{DEPTH, OUTER_PARTS},
    };
    fn adjust(part: &mut Part) {
        let name = part.name.as_str();
        if OUTER_PARTS.contains(&name)
            || LIMBS
                .iter()
                .any(|l| name == l.half_overlay || name == l.filler_overlay)
        {
            let mut cap = Vec3::ZERO;
            let mut inset = Vec3::ZERO;
            for face in &mut part.polygons {
                let normal = Vec3::from_array(face.normal);
                let pos = |v: &[f32; 5]| Vec3::new(v[0], v[1], v[2]);
                let center = (pos(&face.vertices[0]) + pos(&face.vertices[2])) * 0.5;
                let mut edge = Vec3::ZERO;
                if face.vertices[0][3..] != face.vertices[2][3..] {
                    cap = center;
                    inset = normal * DEPTH;
                } else {
                    let side = (center - cap).dot(normal);
                    if side < 0.0 {
                        edge = normal * (-2.0 * side);
                    }
                }
                for v in &mut face.vertices {
                    let pt = pos(v) + edge - inset;
                    v[..3].copy_from_slice(&pt.to_array());
                }
            }
        }
        for child in &mut part.children {
            adjust(child);
        }
    }
    adjust(&mut model);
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
    let id = match arm {
        None => skin.to_owned(),
        Some(left) => format!("{skin}#sleeve{left}"),
    };
    let key = (id, slim);
    if let Some(model) = game.skin_3d.borrow_mut().get(&key) {
        return Some(model);
    }
    let part = base()?;
    ensure(game, skin);
    let downloader = game.skin_downloads.borrow();
    let pixels = downloader.image(skin)?;
    let model = std::sync::Arc::new(
        skin_layers::extrude(part, pixels, skin_layers::SIZE, skin_layers::DEPTH)
            .map(fit)
            .unwrap_or_else(|| part.clone()),
    );
    game.skin_3d.borrow_mut().insert(key, model.clone());
    Some(model)
}
