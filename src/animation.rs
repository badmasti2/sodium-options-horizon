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
    if [
        "fusion",
        "fusion_connect",
        "fusion_overlay",
        "fusion_random",
        "fusion_continuous",
        "fusion_emissive",
        "fusion_tint",
    ]
    .iter()
    .any(|k| !enabled(k))
    {
        for path in source.list_under("assets", &["textures"]) {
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
    if files.is_empty() && removed.is_empty() {
        return root;
    }
    let blocks = root.runtime_block_sprites().to_vec();
    root.with_runtime_texture_changes(files, &removed, blocks)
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
    let mut png = Vec::new();
    let mut enc = png::Encoder::new(&mut png, bw as u32, (bh * count) as u32);
    enc.set_color(png::ColorType::Rgba);
    enc.set_depth(png::BitDepth::Eight);
    enc.write_header().ok()?.write_image_data(&combined).ok()?;
    Some((png, timing))
}
