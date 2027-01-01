//! Bake static Fusion composite entries into a plain model at resource reload.
//! Leave the original untouched if any selected entry needs runtime context.
use serde_json::{Map, Value, json};

fn vector(v: &Value) -> Option<[f64; 3]> {
    let [x, y, z] = v.as_array()?.as_slice() else {
        return None;
    };
    Some([x.as_f64()?, y.as_f64()?, z.as_f64()?])
}

fn translate(value: &mut Value, delta: [f64; 3]) -> Option<[f64; 3]> {
    let old = vector(value)?;
    let moved = [0, 1, 2].map(|n| old[n] + delta[n]);
    if !moved.iter().all(|v| (-16.0..=32.0).contains(v)) {
        return None;
    }
    *value = json!(moved);
    Some(old)
}

fn move_box(el: &mut Value, delta: [f64; 3]) -> Option<()> {
    if delta == [0.; 3] {
        return Some(());
    }
    let [x, y, z] = translate(el.get_mut("from")?, delta)?;
    let [a, b, c] = translate(el.get_mut("to")?, delta)?;
    if let Some(rotation) = el.get_mut("rotation") {
        translate(rotation.get_mut("origin")?, delta)?;
    }
    // UVs are derived before a Fusion transform. Avoid sliding them on the box.
    for (dir, face) in el.get_mut("faces")?.as_object_mut()? {
        face.as_object()?;
        if face.get("uv").is_some() {
            continue;
        }
        face["uv"] = json!(match dir.as_str() {
            "north" => [16. - a, 16. - b, 16. - x, 16. - y],
            "south" => [x, 16. - b, a, 16. - y],
            "west" => [z, 16. - b, c, 16. - y],
            "east" => [16. - c, 16. - b, 16. - z, 16. - y],
            "up" => [x, z, a, c],
            "down" => [x, 16. - c, a, 16. - z],
            _ => return None,
        });
    }
    Some(())
}

fn resolve<'a>(map: &'a Map<String, Value>, mut texture: &'a str) -> Option<&'a str> {
    for _ in 0..32 {
        let Some(key) = texture.strip_prefix('#') else {
            return Some(texture);
        };
        texture = map.get(key)?.as_str()?;
    }
    None
}

pub fn bake(bytes: &[u8], mut fetch: impl FnMut(&str) -> Option<Vec<u8>>) -> Option<Vec<u8>> {
    let mut model: Value = serde_json::from_slice(bytes).ok()?;
    let obj = model.as_object_mut()?;
    if obj.get("loader")? != "fusion:model"
        || !matches!(obj.get("type")?.as_str()?, "fusion:composite" | "composite")
    {
        return None;
    }
    if obj.contains_key("shade_direction_override")
        || obj.get("emissive") == Some(&Value::Bool(true))
    {
        return None;
    }
    let series = obj.remove("models")?;
    let parts = series.as_array()?;
    if parts.is_empty() || parts.len() > 64 {
        return None;
    }
    let common = obj.remove("textures").unwrap_or_else(|| json!({}));
    let mut textures = Map::new();
    let mut elements = Vec::new();
    let mut particle = None;
    let mut remaining = 2usize << 20;
    let mut load = |id: &str| {
        let (ns, path) = id.split_once(':').unwrap_or(("minecraft", id));
        if ns.is_empty()
            || path.is_empty()
            || ns.len() + path.len() > 512
            || !ns
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b"_.-".contains(&b))
            || matches!(ns, "." | "..")
            || path.split('/').any(|s| matches!(s, "" | "." | ".."))
            || !path
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b"_.-/".contains(&b))
        {
            return None;
        }
        let data = fetch(&format!("assets/{ns}/models/{path}.json"))?;
        remaining = remaining.checked_sub(data.len())?;
        serde_json::from_slice::<Value>(&data).ok()
    };
    for part in parts {
        // Java stops at the first unconditional entry in each series.
        let part = if let Some(list) = part.as_array() {
            list.first()?
        } else {
            part
        };
        if part.get("condition").is_some() {
            return None;
        }
        let mut shift = [0.; 3];
        if let Some(t) = part.get("transform") {
            for op in t.as_array()? {
                if op.get("type")? != "translate" {
                    return None;
                }
                for (out, n) in shift.iter_mut().zip(vector(op.get("translation")?)?) {
                    *out += n;
                }
            }
        }
        let item = if part.is_string() {
            part
        } else {
            part.get("model")?
        };
        let mut piece = if let Some(id) = item.as_str() {
            load(id)?
        } else {
            item.clone()
        };
        let mut slots = common.as_object()?.clone();
        let mut geometry = None;
        for depth in 0..16 {
            if piece.get("loader").is_some_and(|l| l != "fusion:model")
                || piece
                    .get("type")
                    .is_some_and(|t| t != "base" && t != "fusion:base")
                || piece.get("emissive") == Some(&Value::Bool(true))
                || piece.get("shade_direction_override").is_some()
            {
                return None;
            }
            if let Some(materials) = piece.get("textures") {
                for (name, material) in materials.as_object()? {
                    slots
                        .entry(name.clone())
                        .or_insert_with(|| material.clone());
                }
            }
            if geometry.is_none() {
                geometry = piece.as_object_mut()?.remove("elements");
            }
            let Some(parent) = piece.get("parent") else {
                break;
            };
            if depth == 15 {
                return None;
            }
            piece = load(parent.as_str()?)?;
        }
        if particle.is_none() {
            particle = resolve(&slots, "#particle").map(str::to_owned);
        }
        let Value::Array(parts) = geometry? else {
            return None;
        };
        if elements.len() + parts.len() > 512 {
            return None;
        }
        for mut el in parts {
            move_box(&mut el, shift)?;
            for face in el.get_mut("faces")?.as_object_mut()?.values_mut() {
                let sprite = resolve(&slots, face.get("texture")?.as_str()?)?;
                if sprite.is_empty() || sprite.len() > 512 || textures.len() >= 3072 {
                    return None;
                }
                let slot = format!("part_{}", textures.len());
                textures.insert(slot.clone(), json!(sprite));
                face["texture"] = json!(format!("#{slot}"));
            }
            elements.push(el);
        }
    }
    let particle = particle.or_else(|| Some(textures.get("part_0")?.as_str()?.to_owned()))?;
    textures.insert("particle".into(), json!(particle));
    for k in ["parent", "loader", "type"] {
        obj.remove(k);
    }
    obj.insert("textures".into(), Value::Object(textures));
    obj.insert("elements".into(), Value::Array(elements));
    let result = serde_json::to_vec(&model).ok()?;
    (result.len() <= 2 << 20).then_some(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn references_material_precedence_and_translated_uv() {
        let base = json!({"textures":{"face":"minecraft:block/green"},"elements":[{"from":[1,0,2],"to":[8,6,8],"faces":{"north":{"texture":"#face"}}}]});
        let src = json!({"type":"composite","loader":"fusion:model","models":[["block/green","block/bad"],{"model":{"parent":"test:block/green","textures":{"face":"minecraft:block/red"}},"transform":[{"type":"translate","translation":[1,8,0]}]}]});
        let out = bake(&serde_json::to_vec(&src).unwrap(), |p| {
            p.ends_with("/green.json")
                .then(|| serde_json::to_vec(&base).unwrap())
        })
        .unwrap();
        let model: Value = serde_json::from_slice(&out).unwrap();
        let moved = &model["elements"][1];
        assert_eq!(model["elements"].as_array().unwrap().len(), 2);
        assert_eq!(model["textures"]["part_0"], "minecraft:block/green");
        assert_eq!(model["textures"]["part_1"], "minecraft:block/red");
        assert_eq!(moved["from"], json!([2., 8., 2.]));
        assert_eq!(moved["faces"]["north"]["uv"], json!([8., 10., 15., 16.]));
    }
    #[test]
    fn bad_or_dynamic_pieces_never_leave_a_partial_result() {
        for item in [
            json!("../bad"),
            json!("..:cube"),
            json!("loop"),
            json!({"model":"invalid","condition":{"type":"biome"}}),
            json!({"model":"invalid","transform":[{"type":"rotate"}]}),
        ] {
            let input = json!({"type":"fusion:composite","loader":"fusion:model","models":[item]});
            assert!(
                bake(&serde_json::to_vec(&input).unwrap(), |name| {
                    assert_eq!(name, "assets/minecraft/models/loop.json");
                    Some(br#"{"parent":"loop"}"#.to_vec())
                })
                .is_none()
            );
        }
    }
}
