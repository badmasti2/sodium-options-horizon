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
    continuity(&root, &mut files, &mut removed);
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
            if enabled("fusion") {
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
    if enabled("fusion") && source.underlay().is_some() {
        // Restrict conversion to pack overrides. Vanilla block models stay on disk.
        let mut left = 16_u64 << 20;
        for path in source.list_under("assets", &["models/block"]) {
            if left == 0 {
                break;
            }
            if !path.ends_with(".json")
                || source.folder_of(&path).as_deref() == Some(root.prepared())
            {
                continue;
            }
            let mut load = |name: &str| {
                let bytes = source.read_limited(name, left.min(256 << 10)).ok()?;
                left -= bytes.len() as u64;
                Some(bytes)
            };
            let Some(bytes) = load(&path) else { continue };
            if !bytes.windows(9).any(|w| w == b"composite") {
                continue;
            }
            if let Some(model) = sodium_options::fusion_models::bake(&bytes, load)
                && model.len() <= left as usize
            {
                left -= model.len() as u64;
                files.insert(path, Resource::bytes(model));
            }
        }
    }
    grass(source, &mut files);
    grass_sprites(source, &mut files);
    crate::game::sodium_entities::apply(source, &mut files, &mut removed);
    if files.is_empty() && removed.is_empty() {
        return root;
    }
    let blocks = root.runtime_block_sprites().to_vec();
    root.with_runtime_texture_changes(files, &removed, blocks)
}

fn continuity(
    root: &ResourceRoot,
    files: &mut BTreeMap<String, Resource>,
    removed: &mut BTreeSet<String>,
) {
    let source = root.source();
    // The prepared path can be a generated mod-content cache. Walk past
    // runtime sprites, selected packs and native-mod layers to the base assets.
    let mut vanilla = source;
    while let Some(lower) = vanilla.underlay() {
        vanilla = lower;
    }
    let programmer = std::cell::OnceCell::<Option<ResourceSource>>::new();
    let mut conditions = BTreeMap::new();
    let mut remaining = MAX_BYTES;
    for path in horizon_optifine::properties_files(source, "ctm") {
        if !enabled("continuity") {
            removed.insert(path);
            continue;
        }
        let Ok(mut data) = source.read_limited(&path, 256 << 10) else {
            continue;
        };
        let props = Properties::parse(&String::from_utf8_lossy(&data));
        let method = props.get("method").unwrap_or("ctm");
        let key = match method {
            m if m.starts_with("overlay") => "ctm_overlay",
            "random" => "ctm_random",
            "repeat" | "pattern" => "ctm_repeat",
            "fixed" | "static" => "ctm_fixed",
            "ctm" | "ctm_compact" | "glass" => "ctm_join",
            _ => "ctm_edges",
        };
        if !enabled(key) {
            removed.insert(path);
            continue;
        }
        if let Some(value) = props.get("resourceCondition") {
            // Directory-backed files retain their origin even when an override
            // is byte-identical. Cache the decision across rules for this reload.
            let matches = value
                .split('|')
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .all(|condition| {
                    if let Some(&previous) = conditions.get(condition) {
                        return previous;
                    }
                    let (id, pack) = condition.split_once('@').unwrap_or((condition, "default"));
                    let (ns, name) = id.split_once(':').unwrap_or(("minecraft", id));
                    if !matches!(pack, "default" | "programmer_art") {
                        return true;
                    }
                    let asset = format!("assets/{ns}/{name}");
                    if !horizon_optifine::valid(&asset) || !source.contains(&asset) {
                        return true;
                    }
                    let reference = if pack == "default" {
                        Some(vanilla)
                    } else {
                        programmer
                            .get_or_init(|| {
                                let name = "assets/minecraft/resourcepacks/programmer_art.zip";
                                let base = vanilla.folder_of(name);
                                ResourceSource::archive(
                                    &base.as_deref().unwrap_or(root.prepared()).join(name),
                                )
                                .ok()
                            })
                            .as_ref()
                    };
                    let same = reference.is_some_and(|base| {
                        if !base.contains(&asset) {
                            return false;
                        }
                        let folder = source.folder_of(&asset);
                        let expected = base.folder_of(&asset);
                        if folder.is_some() || expected.is_some() {
                            return folder == expected;
                        }
                        // shortcut: archives and merged bytes have no sourcePackId.
                        // Keep a bounded content check until Horizon exposes one.
                        let cap = remaining.min(8 << 20) as u64;
                        let Ok(active) = source.read_limited(&asset, cap) else {
                            return false;
                        };
                        remaining -= active.len();
                        base.read_limited(&asset, active.len() as u64)
                            .is_ok_and(|original| original == active)
                    });
                    if conditions.len() < 4096 {
                        conditions.insert(condition.to_owned(), same);
                    }
                    same
                });
            if !matches {
                removed.insert(path);
                continue;
            }
        }
        // A later property replaces an earlier one. Leave the original bytes,
        // escapes and continuations intact. Commas in block-state lists are data.
        let original = data.len();
        if props.get("method").is_none() {
            data.extend_from_slice(b"\n\nmethod=ctm\n");
        }
        for k in ["tiles", "faces", "weights"] {
            if let Some(v) = props.get(k)
                && !v.contains(['\n', '\r', '\\'])
                && (v.contains(',') || k == "weights" && v.contains('-'))
            {
                let fixed = if k == "weights" {
                    sodium_options::sheets::weights(v)
                } else {
                    v.replace(',', " ")
                };
                data.extend_from_slice(format!("\n\n{k}={fixed}\n").as_bytes());
            }
        }
        if data.len() != original {
            files.insert(path, Resource::bytes(data));
        }
    }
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
    let mut metadata: serde_json::Value = serde_json::from_slice(bytes).ok()?;
    metadata.as_object_mut()?.remove("fusion");
    let animated = metadata.get("animation").is_some();
    let (cols, rows, method, seed, per_tile) = match meta.kind {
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
        Kind::Scrolling(data) if enabled("fusion_scrolling") && !animated => {
            let (strip, timing) = scroll_frames(src, original, data, pixels_left)?;
            files.insert(original.to_owned(), Resource::bytes(strip));
            files.insert(path.to_owned(), Resource::bytes(timing));
            return Some(());
        }
        Kind::Continuous { columns, rows } if enabled("fusion_continuous") => {
            (columns, rows, "method=repeat", 0, false)
        }
        Kind::Random {
            columns,
            rows,
            source,
            seed,
            sub_texture: None,
            per_tile_animation,
        } if enabled("fusion_random") => {
            let method = match source {
                RandomSource::Position => "method=random\nsymmetry=all",
                RandomSource::PositionAxis => "method=random\nsymmetry=opposite",
                RandomSource::PositionFacing => "method=random",
            };
            (columns, rows, method, seed.unwrap_or(0), per_tile_animation)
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
    let dimensions = if let Some(animation) = metadata.get("animation") {
        let object = animation.as_object()?;
        let parse = |key: &str| {
            object
                .get(key)
                .map_or(Some(None), |v| Some(Some(u32::try_from(v.as_u64()?).ok()?)))
        };
        Some((parse("width")?, parse("height")?))
    } else {
        None
    };
    let grid = sodium_options::sheets::Grid::new((w, h), (cols, rows), dimensions, per_tile)?;
    let (tw, th) = (grid.width, grid.height);
    let tile_meta = if animated {
        let anim = metadata.get_mut("animation")?.as_object_mut()?;
        anim.insert("width".into(), json!(tw));
        anim.insert("height".into(), json!(th));
        Some(Resource::bytes(serde_json::to_vec(&metadata).ok()?))
    } else {
        None
    };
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
        tile.clear();
        for frame in 0..grid.frames {
            for y in 0..th {
                let start = grid.row(k, frame, y);
                tile.extend_from_slice(&pixels[start..start + tw as usize * 4]);
            }
        }
        let image = Resource::bytes(png_rgba(tw, th * grid.frames, &tile)?);
        if let Some(m) = &tile_meta {
            staged.push((format!("{dest}.mcmeta"), m.clone()));
            if i == 0 {
                // Keep a valid fallback sprite for items and non-CTM faces.
                staged.push((original.to_owned(), image.clone()));
                staged.push((path.to_owned(), m.clone()));
            }
        }
        staged.push((dest, image));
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
    let mut groups: BTreeMap<String, Vec<(String, Properties)>> = BTreeMap::new();
    for path in properties_files_in(source, &roots, "anim")
        .into_iter()
        .take(MAX_FRAMES)
    {
        if properties == 0 {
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
        if from.ends_with(".png") && to.ends_with(".png") && to.contains("/textures/") {
            groups.entry(to).or_default().push((from, p));
        }
    }
    for (to, list) in groups {
        if budget == 0 {
            break;
        }
        let meta = format!("{to}.mcmeta");
        if let Some((img, timing)) = convert(source, list, &to, &meta, &mut budget) {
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

use sodium_options::regions::{self, Track};

struct Strip {
    x: usize,
    y: usize,
    w: usize,
    h: usize,
    stride: usize,
    pixels: Vec<u8>,
}

fn read_strip(
    source: &ResourceSource,
    from: &str,
    p: &Properties,
    bw: usize,
    bh: usize,
    budget: &mut usize,
) -> Option<(Strip, Track)> {
    let read = |k: &str| p.get(k)?.parse::<usize>().ok();
    let (x, y, w, h) = (read("x")?, read("y")?, read("w")?, read("h")?);
    if w == 0 || h == 0 || x > bw || y > bh || w > bw - x || h > bh - y {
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
    let remaining = budget.checked_sub(sw * sh * 4)?;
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
    let speed = setting("anim_speed").max(1) as u64;
    let scale = |v: usize| {
        ((v.min(i32::MAX as usize) as u64 * 100 + speed / 2) / speed).min(i32::MAX as u64) as u32
    };
    let blend = match setting("anim_blend") {
        1 => true,
        2 => false,
        _ => p
            .get("interpolate")
            .is_some_and(|v| v.eq_ignore_ascii_case("true")),
    };
    let skip = if blend { scale(number("skip", 0)?) } else { 0 };
    let mut frames = Vec::new();
    for i in 0..count.max(last + 1) {
        let key = format!("tile.{i}");
        if i >= count && !options.contains_key(key.as_str()) {
            continue;
        }
        let tile = options
            .get(key.as_str())
            .map_or(Some(i as i32), |v| v.parse::<i32>().ok())?;
        let time = number(&format!("duration.{i}"), duration)?;
        if !(1..=i32::MAX as usize).contains(&time) {
            return None;
        }
        regions::add_frame(
            &mut frames,
            tile.clamp(0, count as i32 - 1) as usize,
            scale(time).max(1),
            skip,
        );
    }
    if p.get("loop")
        .is_some_and(|v| v.eq_ignore_ascii_case("false"))
    {
        // shortcut: Horizon has only a repeating atlas clock. Hold for the
        // maximum frame time until it exposes on-bind/restart notifications.
        let end = frames.last_mut()?;
        end.1 = i32::MAX as u32;
        let index = end.0;
        if blend {
            frames.push((index, 1));
        }
    }
    let (_, _, pixels) = decode_bytes(&sheet).ok()?;
    if pixels.len() != sw * sh * 4 {
        return None;
    }
    *budget = remaining;
    Some((
        Strip {
            x,
            y,
            w,
            h,
            stride: sw * 4,
            pixels,
        },
        Track { frames, blend },
    ))
}

fn convert(
    source: &ResourceSource,
    list: Vec<(String, Properties)>,
    to: &str,
    meta: &str,
    budget: &mut usize,
) -> Option<(Vec<u8>, Vec<u8>)> {
    let mut metadata: serde_json::Value = if source.contains(meta) {
        let data = source.read_limited(meta, 1 << 20).ok()?;
        serde_json::from_slice(&data).ok()?
    } else {
        json!({})
    };
    if metadata.as_object()?.contains_key("animation") {
        return None;
    }
    let base = source
        .read_limited(to, (*budget).min(16 << 20) as u64)
        .ok()?;
    let (bw, bh) = png_bytes_size(&base)?;
    let (bw, bh) = (bw as usize, bh as usize);
    if bw == 0 || bh == 0 || bw > 4096 || bh > 4096 {
        return None;
    }
    let stride = bw * bh * 4;
    let mut strips = Vec::new();
    let mut tracks = Vec::new();
    for (from, p) in list.into_iter().take(64) {
        if let Some((strip, track)) = read_strip(source, &from, &p, bw, bh, budget) {
            strips.push(strip);
            tracks.push(track);
        }
    }
    if let ([s], [t]) = (strips.as_slice(), tracks.as_slice())
        && s.w == bw
        && s.h == bh
        && s.stride == bw * 4
        && s.pixels.len() % stride == 0
    {
        let frames: Vec<_> = t
            .frames
            .iter()
            .map(|&(index, time)| json!({"index":index,"time":time}))
            .collect();
        metadata["animation"] =
            json!({"width":bw,"height":bh,"frames":frames,"interpolate":t.blend});
        return Some((
            png_rgba(bw as u32, (s.pixels.len() / s.stride) as u32, &s.pixels)?,
            serde_json::to_vec(&metadata).ok()?,
        ));
    }
    let limit = MAX_FRAMES.min(65536 / bh).min(*budget / stride);
    if strips.is_empty() || limit == 0 {
        return None;
    }
    let (_, _, ground) = decode_bytes(&base).ok()?;
    if ground.len() != stride {
        return None;
    }
    let mut combined = Vec::<u8>::new();
    let mut frames = Vec::new();
    // Limit both generated bytes and work from overlapping layers. If an
    // excessive joint cycle cannot fit, retain the first valid animation.
    let mut native = None;
    while !tracks.is_empty() {
        let painted: usize = strips.iter().map(|s| s.w * s.h * 4).sum();
        let bounded = limit.min((MAX_BYTES * 2) / painted);
        combined.clear();
        frames.clear();
        native = regions::compose(&tracks, bounded, |samples, time| {
            let pos = combined.len();
            combined.extend_from_slice(&ground);
            for (strip, sample) in strips.iter().zip(samples) {
                for row in 0..strip.h {
                    let start = (sample.frame * strip.h + row) * strip.stride;
                    let dst = pos + ((strip.y + row) * bw + strip.x) * 4;
                    let width = strip.w * 4;
                    let pixels = &mut combined[dst..dst + width];
                    if sample.elapsed == 0 {
                        pixels.copy_from_slice(&strip.pixels[start..start + width]);
                    } else {
                        let other = (sample.next * strip.h + row) * strip.stride;
                        for (k, c) in pixels.iter_mut().enumerate() {
                            *c = sample.channel(strip.pixels[start + k], strip.pixels[other + k]);
                        }
                    }
                }
            }
            frames.push(json!({"index":pos/stride,"time":time}));
        });
        if native.is_some() || tracks.len() == 1 {
            break;
        }
        tracks.truncate(1);
        strips.truncate(1);
    }
    let interpolate = native?;
    *budget = budget.checked_sub(combined.len())?;
    let png = png_rgba(bw as u32, (bh * frames.len()) as u32, &combined)?;
    metadata["animation"] =
        json!({"width":bw,"height":bh,"frames":frames,"interpolate":interpolate});
    Some((png, serde_json::to_vec(&metadata).ok()?))
}

fn png_rgba(width: u32, height: u32, rgba: &[u8]) -> Option<Vec<u8>> {
    let mut png = Vec::new();
    let mut enc = png::Encoder::new(&mut png, width, height);
    enc.set_color(png::ColorType::Rgba);
    enc.set_depth(png::BitDepth::Eight);
    enc.write_header().ok()?.write_image_data(rgba).ok()?;
    Some(png)
}

// Build the connected sides from the active resource pack at atlas stitch,
// keeping the uncoloured dirt and the biome-tinted grass on their original faces.
fn grass_sprites(source: &ResourceSource, files: &mut BTreeMap<String, Resource>) {
    use sodium_options::grass::{self, LAYERS, SHAPES};
    struct Pixels {
        w: usize,
        h: usize,
        data: Vec<u8>,
        alpha: bool,
    }
    impl Pixels {
        fn sample(&self, x: usize, y: usize, n: usize) -> [u8; 4] {
            let i = 4 * ((x * self.w / n) + (y * self.h / n) * self.w);
            self.data[i..i + 4].try_into().unwrap()
        }
    }
    fn image(src: &ResourceSource, path: &str) -> Option<Pixels> {
        let (namespace, name) = path.split_once(':').unwrap_or(("minecraft", path));
        if namespace.is_empty()
            || name.is_empty()
            || name.contains("..")
            || name.starts_with('/')
            || !namespace
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b"_.-".contains(&b))
            || !name
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b"_.-/".contains(&b))
        {
            return None;
        }
        let path = format!(
            "assets/{namespace}/textures/{}.png",
            name.trim_end_matches(".png")
        );
        let path = if src.contains(&path) {
            path
        } else {
            format!("assets/{namespace}/{}.png", name.trim_end_matches(".png"))
        };
        let data = src.read_limited(&path, 8 << 20).ok()?;
        let (w, h) = png_bytes_size(&data)?;
        if w == 0 || w > 1024 || w != h {
            return None;
        }
        let alpha = matches!(data.get(25), Some(4 | 6));
        let (_, _, data) = decode_bytes(&data).ok()?;
        (data.len() == (w * h * 4) as usize).then_some(Pixels {
            w: w as usize,
            h: h as usize,
            data,
            alpha,
        })
    }
    let mut ready = 0;
    for (i, layer) in LAYERS.iter().enumerate() {
        let id = layer.data;
        let data = source
            .read_limited(
                &format!("assets/minecraft/bettergrass/data/{id}.json"),
                128 << 10,
            )
            .ok()
            .and_then(|b| serde_json::from_slice::<serde_json::Value>(&b).ok());
        let def = data
            .as_ref()
            .and_then(|v| v.get("layers")?.as_array()?.get(usize::from(i == 1)));
        let tex = |kind: &str, name: &str| {
            def.and_then(|d| d.get("textures")?.get(kind)?.as_str())
                .and_then(|s| image(source, s))
                .or_else(|| image(source, &format!("minecraft:block/{name}")))
        };
        let Some(side) = tex("side", layer.side) else {
            continue;
        };
        let Some(top) = tex("top", layer.top) else {
            continue;
        };
        let mut built = 0;
        for (k, shape) in SHAPES.iter().enumerate() {
            let key = if k == 1 { "blend_up" } else { shape };
            let override_img = def
                .and_then(|d| d.get("textures")?.get("overrides")?.get(*shape)?.as_str())
                .and_then(|s| image(source, s));
            let mask = def
                .and_then(|d| d.get("masks")?.get(key)?.as_str())
                .and_then(|s| image(source, s));
            let w = override_img
                .as_ref()
                .map_or_else(
                    || top.w.max(side.w).max(mask.as_ref().map_or(0, |m| m.w)),
                    |f| f.w,
                )
                .min(512);
            let mut out = Vec::with_capacity(w * w * 4);
            for y in 0..w {
                for x in 0..w {
                    if let Some(art) = &override_img {
                        out.extend_from_slice(&art.sample(x, y, w));
                        continue;
                    }
                    let band = if let Some(m) = &mask {
                        let pixel = m.sample(if k == 1 { w - x - 1 } else { x }, y, w);
                        if pixel[if m.alpha { 3 } else { 0 }] == 255 {
                            2
                        } else {
                            0
                        }
                    } else {
                        grass::band(k, (x as f32 + 0.5) / w as f32, (y as f32 + 0.5) / w as f32)
                    };
                    let mut pixel = side.sample(x, y, w);
                    if i == 0 {
                        if mask.is_some() && band == 2 {
                            pixel = top.sample(x, y, w)
                        } else if band == 1 && setting("grass_layers") != 2 {
                            for c in &mut pixel[..3] {
                                *c = (*c as u16 * 11 / 16) as u8
                            }
                        }
                    } else if band == 2 {
                        pixel = top.sample(x, y, w);
                    }
                    out.extend_from_slice(&pixel);
                }
            }
            let Some(png) = png_rgba(w as u32, w as u32, &out) else {
                break;
            };
            files.insert(
                format!(
                    "assets/sodium_options/textures/{}.png",
                    grass::name(layer, k)
                ),
                Resource::bytes(png),
            );
            built += 1;
        }
        if built == 3 {
            ready |= 1 << i
        }
    }
    if ready & 3 != 3 {
        ready &= !3;
    }
    grass::loaded(ready);
}
