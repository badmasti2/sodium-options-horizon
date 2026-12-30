// Convert pack animations once, before Horizon stitches its texture atlas.
// The game owns playback, interpolation, animation settings and GPU uploads.
use horizon_assets::resource_source::{Resource, ResourceRoot, ResourceSource};
use horizon_client::hud::{decode_bytes, png_bytes_size};
use horizon_optifine::{Properties, properties_files_in, resolve};
use serde_json::json;
use std::collections::BTreeMap;

const MAX_FRAMES: usize = 4096;
const MAX_BYTES: usize = 64 << 20;

pub fn stage(root: &ResourceRoot) -> Option<ResourceRoot> {
    let source = root.source();
    let mut files = BTreeMap::new();
    let mut budget = MAX_BYTES;
    let mut properties = 4usize << 20;
    for path in properties_files_in(source, &["animatica", "mcpatcher", "optifine"], "anim")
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
    if files.is_empty() {
        return None;
    }
    let blocks = root.runtime_block_sprites().to_vec();
    eprintln!(
        "Sodium Options: {} custom texture animation(s) staged",
        files.len() / 2
    );
    Some(root.clone().with_runtime_textures(files, blocks))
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
        frames.push(json!({"index":tile,"time":time}));
    }
    let interpolate = p
        .get("interpolate")
        .is_some_and(|v| v.eq_ignore_ascii_case("true"));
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
