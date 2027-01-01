// Convert pack animations once, before Horizon stitches its texture atlas.
// The game owns playback, interpolation, animation settings and GPU uploads.
use horizon_assets::resource_source::{Resource, ResourceRoot, ResourceSource};
use horizon_client::hud::{decode_bytes, png_bytes_size};
use horizon_optifine::{Properties, properties_files_in, resolve};
use serde_json::json;
use std::collections::BTreeMap;

const MAX_FRAMES: usize = 4096;
const MAX_BYTES: usize = 64 << 20;

use sodium_options::features::{enabled, number as setting};
use std::collections::BTreeSet;

/// Work on the merged pack view. Never rewrite files or drop another mod's sprites.
pub fn stage(root: ResourceRoot) -> ResourceRoot {
    let source = root.source();
    let mut files = BTreeMap::new();
    let mut removed = BTreeSet::new();
    if enabled("animatica") {
        animations(source, &mut files);
    }
    if !enabled("continuity")
        || [
            "ctm_join",
            "ctm_edges",
            "ctm_overlay",
            "ctm_random",
            "ctm_repeat",
            "ctm_fixed",
        ]
        .iter()
        .any(|k| !enabled(k))
    {
        for path in horizon_optifine::properties_files(source, "ctm") {
            if !enabled("continuity") {
                removed.insert(path);
                continue;
            }
            let Ok(data) = source.read_limited(&path, 256 << 10) else {
                continue;
            };
            let props = Properties::parse(&String::from_utf8_lossy(&data));
            let setting = match props.get("method").unwrap_or("ctm") {
                m if m.starts_with("overlay") => "ctm_overlay",
                "random" => "ctm_random",
                "repeat" | "pattern" => "ctm_repeat",
                "fixed" => "ctm_fixed",
                "ctm" | "ctm_compact" | "glass" => "ctm_join",
                _ => "ctm_edges",
            };
            if !enabled(setting) {
                removed.insert(path);
            }
        }
    }
    let filter = [
        "fusion",
        "fusion_connect",
        "fusion_overlay",
        "fusion_random",
        "fusion_continuous",
        "fusion_scrolling",
        "fusion_emissive",
        "fusion_tint",
    ]
    .iter()
    .any(|k| !enabled(k));
    {
        let mut pixels_left = MAX_BYTES;
        let mut tiles_left = 1024u32;
        let suffix = horizon_optifine::emissive::suffix(source);
        let kind = if filter { "textures" } else { "textures/block" };
        for path in source.list_under("assets", &[kind]) {
            if !path.ends_with(".png.mcmeta") {
                continue;
            }
            let Ok(bytes) = source.read_limited(&path, 1 << 20) else {
                continue;
            };
            if !bytes.windows(6).any(|s| s == b"fusion") {
                continue;
            }
            let Ok(mut meta) = serde_json::from_slice::<serde_json::Value>(&bytes) else {
                continue;
            };
            if enabled("fusion") && meta.get("animation").is_none() {
                let _ = fusion_sheet(
                    source,
                    &mut files,
                    &path,
                    &bytes,
                    &mut pixels_left,
                    &mut tiles_left,
                    &suffix,
                );
            }
            if !filter || files.contains_key(&path) {
                continue;
            }
            let Some(value) = meta.get_mut("fusion") else {
                continue;
            };
            let mut changed = true;
            if !enabled("fusion") {
                meta.as_object_mut().unwrap().remove("fusion");
            } else {
                changed = filter_fusion(value);
            }
            if changed && let Ok(out) = serde_json::to_vec(&meta) {
                files.insert(path, Resource::bytes(out));
            }
        }
    }
    grass(source, &mut files);
    crate::game::sodium_entities::apply(source, &mut files, &mut removed);
    if files.is_empty() && removed.is_empty() {
        return root;
    }
    let blocks = root.runtime_block_sprites().to_vec();
    root.with_runtime_texture_changes(files, &removed, blocks)
}

// The native Fusion painter handles connecting sheets. Prepare other sheet kinds
// once at reload for the existing CTM picker or animation atlas.
fn fusion_sheet(
    src: &ResourceSource,
    files: &mut BTreeMap<String, Resource>,
    path: &str,
    bytes: &[u8],
    pixels_left: &mut usize,
    tiles_left: &mut u32,
    suffix: &str,
) -> Option<()> {
    use horizon_optifine::fusion::texture::{Kind, Meta, RandomSource, RenderType, Tinting};
    let original = path.strip_suffix(".mcmeta")?;
    let (ns, name) = original
        .strip_prefix("assets/")?
        .split_once("/textures/block/")?;
    let sprite = format!("{ns}:block/{}", name.strip_suffix(".png")?);
    if horizon_optifine::ctm::sprite_path(&sprite)?.as_str() != original
        || !horizon_optifine::valid(original)
        || !original
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b"-_./".contains(&b))
        || files.contains_key(original)
    {
        return None;
    }
    let meta = Meta::from_mcmeta(std::str::from_utf8(bytes).ok()?).ok()??;
    let folder = format!(
        "assets/sodium_options/optifine/ctm/fusion/{ns}/{}",
        name.strip_suffix(".png")?
    );
    let (cols, rows, method, seed) = match meta.kind {
        Kind::Base if *tiles_left > 0 && src.contains(original) => {
            // The native atlas already pairs OptiFine overlays. Alias the original
            // image lazily, preserving any explicit overlay supplied by the pack.
            if meta.base.emissive
                && meta.base.render_type != Some(RenderType::Translucent)
                && enabled("fusion_emissive")
                && !name.strip_suffix(".png")?.ends_with(suffix)
                && !suffix.is_empty()
                && suffix
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"-_.".contains(&b))
            {
                let glow = format!("{}{suffix}.png", original.strip_suffix(".png")?);
                if !src.contains(&glow) {
                    files
                        .entry(glow)
                        .or_insert_with(|| Resource::file(src.clone(), original.to_owned()));
                }
            }
            // shortcut: the static CTM tint pass handles cutout and opaque
            // sprites. Translucent and connected layers need a material hook.
            if enabled("fusion_tint")
                && meta.base.render_type != Some(RenderType::Translucent)
                && let Some(tint) = meta.base.tinting
            {
                let block = match tint {
                    Tinting::Grass => "grass_block",
                    Tinting::Foliage => "oak_leaves",
                    // The fluid has a particle-only block tint. The cauldron samples biome water.
                    Tinting::Water => "water_cauldron",
                };
                let props = format!("{folder}/tint.properties");
                if !src.contains(&props) && !files.contains_key(&props) {
                    let rule = format!(
                        "matchTiles={sprite}\nmethod=overlay_fixed\ntiles={sprite}\ntintIndex=0\ntintBlock=minecraft:{block}\nprioritize=false\nweight=-32768\n"
                    );
                    files.insert(props, Resource::bytes(rule.into_bytes()));
                }
            }
            *tiles_left -= 1;
            return Some(());
        }
        Kind::Scrolling(data) if enabled("fusion_scrolling") => {
            let (strip, timing) = scroll_frames(src, original, data, pixels_left)?;
            files.insert(original.to_owned(), Resource::bytes(strip));
            files.insert(path.to_owned(), Resource::bytes(timing));
            return Some(());
        }
        Kind::Continuous { columns, rows } if enabled("fusion_continuous") => {
            (columns, rows, "method=repeat", 0)
        }
        Kind::Random {
            columns,
            rows,
            source,
            seed,
            sub_texture: None,
            per_tile_animation: false,
        } if enabled("fusion_random") => {
            let method = match source {
                RandomSource::Position => "method=random\nsymmetry=all",
                RandomSource::PositionAxis => "method=random\nsymmetry=opposite",
                RandomSource::PositionFacing => "method=random",
            };
            (columns, rows, method, seed.unwrap_or(0))
        }
        _ => return None,
    };
    let count = cols.checked_mul(rows)?;
    if count < 2 || count > *tiles_left {
        return None;
    }
    let props = format!("{folder}/tiles.properties");
    if src.contains(&props) || files.contains_key(&props) {
        return None;
    }
    let sheet = src
        .read_limited(original, (*pixels_left).min(16 << 20) as u64)
        .ok()?;
    let (w, h) = png_bytes_size(&sheet)?;
    if w == 0 || h == 0 || w > 4096 || h > 4096 || w % cols != 0 || h % rows != 0 {
        return None;
    }
    let (tw, th) = (w / cols, h / rows);
    if tw != th {
        return None;
    }
    let size = w as usize * h as usize * 4;
    *pixels_left = pixels_left.checked_sub(size)?;
    let (_, _, pixels) = decode_bytes(&sheet).ok()?;
    if pixels.len() != size {
        return None;
    }
    let mut staged = Vec::with_capacity(count as usize);
    let mut tile = Vec::with_capacity(size / count as usize);
    // shortcut: native CTM uses its own position hash. A seed rotates its tile
    // order until the host exposes the Java random source.
    let offset = seed.rem_euclid(count as i64) as u32;
    for i in 0..count {
        let dest = format!("{folder}/{i}.png");
        if src.contains(&dest) || files.contains_key(&dest) {
            return None;
        }
        let k = (i + offset) % count;
        let first = k / cols * th;
        tile.clear();
        for y in first..first + th {
            let start = ((y * w + k % cols * tw) * 4) as usize;
            tile.extend_from_slice(&pixels[start..start + tw as usize * 4]);
        }
        staged.push((dest, Resource::bytes(png_rgba(tw, th, &tile)?)));
    }
    let rules = format!(
        "matchTiles={sprite}\n{method}\nwidth={cols}\nheight={rows}\ntiles=0-{}\nprioritize=false\nweight=-32768\n",
        count - 1
    );
    *tiles_left -= count;
    files.extend(staged);
    files.insert(props, Resource::bytes(rules.into_bytes()));
    Some(())
}

// Java Fusion moves a view across a source image. Bake that view once and
// delegate playback, pause timing and resource lifetime to the native atlas.
fn scroll_frames(
    src: &ResourceSource,
    image: &str,
    data: horizon_optifine::fusion::texture::Scrolling,
    left: &mut usize,
) -> Option<(Vec<u8>, Vec<u8>)> {
    use horizon_optifine::fusion::texture::{Corner, LoopType};
    let sheet = src.read_limited(image, (*left).min(16 << 20) as u64).ok()?;
    let (w, h) = png_bytes_size(&sheet)?;
    let (fw, fh) = (data.frame_width, data.frame_height);
    if w > 4096 || h > 4096 || fw == 0 || fh == 0 || w < fw || h < fh {
        return None;
    }
    let origin = |c, wrap| {
        let axis = |high, dim: u32, view: u32| match (high, wrap) {
            (false, false) => 0,
            (true, false) => (dim - view) as i32,
            (false, true) => 1 - view as i32,
            (true, true) => dim as i32 - 1,
        };
        (
            axis(matches!(c, Corner::TopRight | Corner::BottomRight), w, fw),
            axis(matches!(c, Corner::BottomLeft | Corner::BottomRight), h, fh),
        )
    };
    let (sx, sy) = origin(data.from, false);
    let (ex, ey) = origin(data.to, data.loop_type == LoopType::Wrap);
    let steps = sx.abs_diff(ex).max(sy.abs_diff(ey));
    let reverse = data.loop_type == LoopType::Reverse;
    let frames = steps + 1;
    if frames as usize > MAX_FRAMES || fh.checked_mul(frames)? > 65536 {
        return None;
    }
    let bytes = (fw as usize * fh as usize * 4).checked_mul(frames as usize)?;
    *left = left.checked_sub(bytes + (w * h * 4) as usize)?;
    let (_, _, rgba) = decode_bytes(&sheet).ok()?;
    if rgba.len() != (w * h * 4) as usize {
        return None;
    }
    let mut strip = Vec::with_capacity(bytes);
    let mut times = Vec::new();
    for i in 0..frames {
        let t = i as f32 / steps.max(1) as f32;
        let lerp = |a: i32, b: i32| (a as f32 + (b - a) as f32 * t + 0.5).floor() as i32;
        let x = lerp(sx, ex).rem_euclid(w as i32) as u32;
        let y = lerp(sy, ey).rem_euclid(h as i32) as u32;
        for row in y..y + fh {
            let start = (row % h * w * 4) as usize;
            let line = &rgba[start..start + (w * 4) as usize];
            let first = fw.min(w - x);
            strip.extend_from_slice(&line[(x * 4) as usize..((x + first) * 4) as usize]);
            strip.extend_from_slice(&line[..((fw - first) * 4) as usize]);
        }
        let pause = if i == steps || (reverse && i == 0) {
            data.loop_pause
        } else {
            0
        };
        let time = data.frame_time.checked_add(pause)?;
        if time == 0 || time > i32::MAX as u32 {
            return None;
        }
        times.push(json!({"index":i,"time":time}));
    }
    if reverse {
        for i in (1..steps).rev() {
            times.push(json!({"index":i,"time":data.frame_time}));
        }
    }
    if times.len() > MAX_FRAMES {
        return None;
    }
    let meta = json!({"animation":{"width":fw,"height":fh,"frames":times}});
    Some((
        png_rgba(fw, fh * frames, &strip)?,
        serde_json::to_vec(&meta).ok()?,
    ))
}

fn filter_fusion(value: &mut serde_json::Value) -> bool {
    let Some(o) = value.as_object_mut() else {
        return false;
    };
    let kind = o
        .get("type")
        .and_then(|v| v.as_str())
        .unwrap_or("base")
        .trim_start_matches("fusion:");
    let keep = match kind {
        "connecting" => {
            enabled("fusion_connect")
                && (enabled("fusion_overlay")
                    || o.get("layout").and_then(|v| v.as_str()) != Some("overlay"))
        }
        "continuous" => enabled("fusion_continuous"),
        "scrolling" => enabled("fusion_scrolling"),
        "random" => enabled("fusion_random"),
        _ => true,
    };
    let mut changed = false;
    if !keep {
        o.insert("type".into(), json!("base"));
        o.remove("sub_texture");
        changed = true;
    }
    if !enabled("fusion_tint") {
        changed |= o.remove("tinting").is_some();
    }
    if !enabled("fusion_emissive") {
        changed |= o.remove("emissive").is_some();
    }
    if let Some(child) = o.get_mut("sub_texture") {
        changed |= filter_fusion(child);
    }
    changed
}

fn grass(source: &ResourceSource, files: &mut BTreeMap<String, Resource>) {
    const FILE: &str = "assets/minecraft/optifine/bettergrass.properties";
    let mut edits = Vec::new();
    for (name, setting) in [
        ("grass", "grass_grass"),
        ("dirt_path", "grass_path"),
        ("mycelium", "grass_mycelium"),
        ("podzol", "grass_podzol"),
        ("crimson_nylium", "grass_nylium"),
        ("warped_nylium", "grass_nylium"),
    ] {
        if !enabled(setting) {
            edits.push(format!("{name}=false"));
        }
        if matches!(name, "grass" | "mycelium" | "podzol")
            && !(enabled(setting) && enabled("grass_snow"))
        {
            edits.push(format!("{name}.snow=false"));
        }
    }
    let layers = setting("grass_layers");
    if layers != 0 {
        edits.push(format!("grass.multilayer={}", layers == 1));
    }
    if edits.is_empty() {
        return;
    }
    let mut bytes = if source.contains(FILE) {
        let Ok(data) = source.read_limited(FILE, 256 << 10) else {
            return;
        };
        data
    } else {
        Vec::new()
    };
    bytes.push(b'\n');
    bytes.extend_from_slice(edits.join("\n").as_bytes());
    files.insert(FILE.into(), Resource::bytes(bytes));
}

fn animations(source: &ResourceSource, files: &mut BTreeMap<String, Resource>) {
    let roots: Vec<_> = [
        ("animatica", "anim_own"),
        ("mcpatcher", "anim_mcpatcher"),
        ("optifine", "anim_optifine"),
    ]
    .into_iter()
    .filter_map(|(folder, key)| enabled(key).then_some(folder))
    .collect();
    if roots.is_empty() {
        return;
    }
    let mut budget = MAX_BYTES;
    let mut properties = 4usize << 20;
    for path in properties_files_in(source, &roots, "anim")
        .into_iter()
        .take(MAX_FRAMES)
    {
        if budget == 0 || properties == 0 {
            break;
        }
        let Ok(data) = source.read_limited(&path, properties.min(256 << 10) as u64) else {
            continue;
        };
        properties = properties.saturating_sub(data.len());
        let p = Properties::parse(&String::from_utf8_lossy(&data));
        let Some(from) = p.get("from").and_then(|v| resolve(&path, v)) else {
            continue;
        };
        let Some(to) = p.get("to").and_then(|v| resolve(&path, v)) else {
            continue;
        };
        if !(from.ends_with(".png") && to.ends_with(".png") && to.contains("/textures/"))
            || files.contains_key(&to)
        {
            continue;
        }
        let meta = format!("{to}.mcmeta");
        if source.contains(&meta) {
            continue;
        }
        if let Some((img, timing)) = convert(source, &p, &from, &to, &mut budget) {
            files.insert(to, Resource::bytes(img));
            files.insert(meta, Resource::bytes(timing));
        }
    }
    if !files.is_empty() {
        eprintln!(
            "Sodium Options: {} custom texture animation(s) staged",
            files.len() / 2
        );
    }
}

fn convert(
    source: &ResourceSource,
    p: &Properties,
    from: &str,
    to: &str,
    budget: &mut usize,
) -> Option<(Vec<u8>, Vec<u8>)> {
    let read = |k: &str| p.get(k)?.parse::<usize>().ok();
    let (x, y, w, h) = (read("x")?, read("y")?, read("w")?, read("h")?);
    if w == 0 || h == 0 {
        return None;
    }
    let base = source
        .read_limited(to, (*budget).min(16 << 20) as u64)
        .ok()?;
    let (bw, bh) = png_bytes_size(&base)?;
    let (bw, bh) = (bw as usize, bh as usize);
    if bw > 4096 || bh > 4096 || x > bw || y > bh || w > bw - x || h > bh - y {
        return None;
    }
    if !enabled("anim_regions") && (w != bw || h != bh) {
        return None;
    }
    let sheet = source
        .read_limited(from, (*budget).min(16 << 20) as u64)
        .ok()?;
    let (sw, sh) = png_bytes_size(&sheet)?;
    let (sw, sh) = (sw as usize, sh as usize);
    let count = sh / h;
    if sw < w || sw > 4096 || sh > 65536 || !(1..=MAX_FRAMES).contains(&count) {
        return None;
    }
    let size = bw * bh * 4 * count;
    *budget = budget.checked_sub(size.max(sw * sh * 4))?;
    let options: BTreeMap<_, _> = p
        .entries
        .iter()
        .map(|(k, v)| (k.as_str(), v.as_str()))
        .collect();
    let number = |k: &str, d: usize| options.get(k).map_or(Some(d), |v| v.parse::<usize>().ok());
    let duration = number("duration", 1)?;
    let last = options
        .keys()
        .filter_map(|s| s.strip_prefix("tile.")?.parse::<usize>().ok())
        .max()
        .unwrap_or(0);
    if last >= MAX_FRAMES {
        return None;
    }
    let mut frames = Vec::new();
    for i in 0..count.max(last + 1) {
        let key = format!("tile.{i}");
        if i >= count && !options.contains_key(key.as_str()) {
            continue;
        }
        let tile = number(&key, i)?;
        let time = number(&format!("duration.{i}"), duration)?;
        if tile >= count || !(1..=i32::MAX as usize).contains(&time) {
            return None;
        }
        let speed = setting("anim_speed") as usize;
        let time = ((time * 100 + speed / 2) / speed).clamp(1, i32::MAX as usize);
        frames.push(json!({"index":tile,"time":time}));
    }
    let interpolate = p
        .get("interpolate")
        .is_some_and(|v| v.eq_ignore_ascii_case("true"));
    let interpolate = match setting("anim_blend") {
        1 => true,
        2 => false,
        _ => interpolate,
    };
    let meta =
        json!({"animation":{"width":bw,"height":bh,"frames":frames,"interpolate":interpolate}});
    let timing = serde_json::to_vec(&meta).ok()?;
    let (_, _, pixels) = decode_bytes(&sheet).ok()?;
    if pixels.len() != sw * sh * 4 {
        return None;
    }
    if w == bw && h == bh && sw == w && sh == count * h {
        return Some((sheet, timing));
    }
    let (_, _, ground) = decode_bytes(&base).ok()?;
    if ground.len() != bw * bh * 4 || bh * count > 65536 {
        return None;
    }
    let mut combined = ground.repeat(count);
    for frame in 0..count {
        for j in 0..h {
            let src = (frame * h + j) * sw * 4;
            let dst = ((frame * bh + y + j) * bw + x) * 4;
            combined[dst..dst + w * 4].copy_from_slice(&pixels[src..src + w * 4]);
        }
    }
    Some((png_rgba(bw as u32, (bh * count) as u32, &combined)?, timing))
}

fn png_rgba(width: u32, height: u32, rgba: &[u8]) -> Option<Vec<u8>> {
    let mut png = Vec::new();
    let mut enc = png::Encoder::new(&mut png, width, height);
    enc.set_color(png::ColorType::Rgba);
    enc.set_depth(png::BitDepth::Eight);
    enc.write_header().ok()?.write_image_data(rgba).ok()?;
    Some(png)
}
