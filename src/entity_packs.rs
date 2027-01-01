// Adapt the merged resource view before Horizon bakes models and the entity atlas.
// Resource aliases share their source. No files in the player's packs are changed.
use super::sodium_rules;
use horizon_assets::resource_source::{Resource, ResourceSource};
use horizon_optifine::{Properties, cem::json::Json};
use sodium_options::features::{enabled, number};
use std::collections::{BTreeMap, BTreeSet};

pub fn apply(
    src: &ResourceSource,
    files: &mut BTreeMap<String, Resource>,
    removed: &mut BTreeSet<String>,
) {
    let mut layers = Vec::new();
    let config="assets/presencefootsteps/config/";
    let mut remaining=4u64<<20;
    for path in src.list(config).into_iter().take(512) {
        let Some(name)=path.strip_prefix(config) else {continue};
        if !(matches!(name,"blockmap.json"|"primitivemap.json"|"acoustics.json") ||
            (name.starts_with("acoustics/") && name.ends_with(".json"))){continue}
        if let Ok(bytes)=src.read_limited(&path,remaining.min(1<<20)){
            remaining=remaining.saturating_sub(bytes.len() as u64);
            layers.push((name.to_owned(),bytes.to_vec()));
        }
    }
    if !layers.is_empty() && let Ok(bytes)=src.read_limited("assets/presencefootsteps/sounds.json",1<<20) {
        layers.push(("sounds.json".to_owned(),bytes.to_vec()));
    }
    let install_steps=sodium_options::acoustics::prepare_pack(layers);
    let (emf, etf) = (enabled("emf"), enabled("etf"));
    let block_heads = src.contains("assets/chat_heads/disable");
    let mut dynamic = sodium_rules::Rules::default();
    if !emf && !etf {
        sodium_options::stage_entity_rules(block_heads, move || {dynamic.install();install_steps();});
        return;
    }
    let mut budget = 64_u64 << 20;
    let mut pending = Plans::default();
    let suffix = horizon_optifine::emissive::suffix(src) + ".png";
    let (extra, skip_e) = if etf {
        extra_suffixes(src, &suffix, &mut budget)
    } else {
        (Vec::new(), false)
    };
    let random = enabled("etf_random");
    let override_base = etf && random && !enabled("etf_prevent_base");
    let blink = enabled("etf_blink");
    let emissive = enabled("etf_emissive");
    let (length, rate) = (number("etf_blink_time"), number("etf_blink_rate"));
    for ns in src.namespaces("assets") {
        let prefix = format!("assets/{ns}/");
        let mut folders = vec!["emf/cem", "optifine/cem"];
        if emf && enabled("emf_legacy") {
            folders.push("mcpatcher/cem");
        }
        if etf {
            folders.extend([
                "etf/random/entity",
                "optifine/random/entity",
                "optifine/mob",
                "mcpatcher/mob",
                "textures/entity",
            ]);
            if enabled("etf_legacy") {
                folders.extend(["mcpatcher/random/entity", "etf/mob", "etf/entity"]);
            }
        }
        for folder in folders {
            let from = format!("{prefix}{folder}/");
            let cem = folder.ends_with("/cem");
            let beside = folder == "textures/entity";
            let to = match folder {
                "mcpatcher/cem" => "optifine/cem",
                "mcpatcher/random/entity" => "optifine/random/entity",
                "etf/entity" | "etf/mob" => "etf/random/entity",
                _ => folder,
            };
            let root = format!("{prefix}{to}");
            for path in src.list(&from) {
                let Some(rest) = path.strip_prefix(&from) else {
                    continue;
                };
                let base = rest.rsplit('/').next().unwrap_or(rest);
                let mut target = format!("{root}/{rest}");
                if cem && emf {
                    if let Some(name) = base.strip_suffix(".jem") {
                        if (!enabled("emf_variants") && numbered(name))
                            || (!enabled("emf_folders") && rest.contains('/'))
                        {
                            removed.insert(path);
                            continue;
                        }
                    }
                    if enabled("emf_folders") {
                        target = target_cem(src, &from, &root, rest, base);
                    }
                }
                if target != path && (src.contains(&target) || files.contains_key(&target)) {
                    continue;
                }
                if cem && emf && (base.ends_with(".jem") || base.ends_with(".jpm")) {
                    if let Some(bytes) = model(src, &path, &target, &mut budget, &mut pending) {
                        files.insert(target, Resource::bytes(bytes));
                        continue;
                    }
                } else if base.ends_with(".properties") && !base.ends_with("_blink.properties") {
                    if cem {
                        if !emf {
                            continue;
                        }
                    } else if !random {
                        if !beside
                            || src.contains(
                                &(path.trim_end_matches(".properties").to_owned() + "2.png"),
                            )
                        {
                            removed.insert(path);
                        }
                        continue;
                    }
                    if let Some(bytes) = rules(src, &path, &mut budget, &mut dynamic) {
                        files.insert(target, Resource::bytes(bytes));
                        continue;
                    }
                } else if etf && base.ends_with(".png") {
                    if (!random && !cem && !beside)
                        || (!blink
                            && (base.ends_with("_blink.png") || base.ends_with("_blink2.png")))
                        || (!emissive && base.ends_with(&suffix))
                    {
                        removed.insert(path);
                        continue;
                    }
                    // Only a random family can replace its unnumbered base.
                    // Visit folders in priority order and keep the first match.
                    if override_base && !cem && !beside
                        && let Some(stem) = path.strip_suffix(".png")
                        && (src.contains(&format!("{stem}2.png"))
                            || src.contains(&format!("{stem}.properties")))
                    {
                        let vanilla = format!("{prefix}textures/entity/{rest}");
                        if src.contains(&vanilla) && !files.contains_key(&vanilla) {
                            files.insert(vanilla.clone(), Resource::file(src.clone(), path.clone()));
                            let dest = vanilla.trim_end_matches(".png");
                            if blink {
                                for ext in ["_blink.png", "_blink2.png", "_blink.properties"] {
                                    let side = format!("{stem}{ext}");
                                    if src.contains(&side) {
                                        files.insert(format!("{dest}{ext}"), Resource::file(src.clone(), side));
                                    }
                                }
                            }
                            if emissive {
                                for ext in std::iter::once(&suffix).chain(&extra) {
                                    let side = format!("{stem}{ext}");
                                    if src.contains(&side) && (!skip_e || ext != "_e.png") {
                                        files.insert(format!("{dest}{suffix}"), Resource::file(src.clone(), side));
                                        break;
                                    }
                                }
                            }
                        }
                    }
                    if emissive {
                        // An entities-only declaration can differ from the native
                        // suffix. Hide just that fallback, never the remapped file.
                        if skip_e && base.ends_with("_e.png") {
                            if !files.contains_key(&path) {
                                removed.insert(path);
                            }
                            continue;
                        }
                        for alias in &extra {
                            if let Some(stem) = target.strip_suffix(alias.as_str()) {
                                let overlay = format!("{stem}{suffix}");
                                if skip_e || !src.contains(&overlay) {
                                    removed.remove(&overlay);
                                    files.entry(overlay).or_insert_with(|| {
                                        Resource::file(src.clone(), path.clone())
                                    });
                                }
                            }
                        }
                    }
                    if random
                        && beside
                        && !base.ends_with("_blink2.png")
                        && let Some(stem) = path.strip_suffix("2.png")
                        && !stem.ends_with(|c: char| c.is_ascii_digit() || c == '_')
                        && src.contains(&format!("{stem}.png"))
                    {
                        let key = format!("{stem}.properties");
                        if !src.contains(&key) {
                            let mut end = 2;
                            while end < 256 && src.contains(&format!("{stem}{}.png", end + 1)) {
                                end += 1;
                            }
                            files.entry(key).or_insert_with(|| {
                                Resource::bytes(format!("skins.1=1-{end}\n").into_bytes())
                            });
                        }
                    }
                    if blink
                        && (length > 0 || rate > 0)
                        && let Some(stem) = target.strip_suffix("_blink.png")
                    {
                        let key = format!("{stem}_blink.properties");
                        let original = path.trim_end_matches(".png").to_owned() + ".properties";
                        let mut data = if src.contains(&key) || src.contains(&original) {
                            let file = if src.contains(&key) { &key } else { &original };
                            let Ok(b) = src.read_limited(file, budget.min(64 << 10)) else {
                                continue;
                            };
                            budget -= b.len() as u64;
                            b
                        } else {
                            Vec::new()
                        };
                        if length > 0 {
                            data.extend(format!("\nblinkLength={length}\n").bytes());
                        }
                        if rate > 0 {
                            data.extend(format!("\nblinkFrequency={rate}\n").bytes());
                        }
                        files.insert(key, Resource::bytes(data));
                    }
                }
                if target != path {
                    files
                        .entry(target)
                        .or_insert_with(|| Resource::file(src.clone(), path));
                }
            }
        }
    }
    if emf {
        for (stem, family) in pending.families {
            let _ = expand_family(src, files, &stem, family, &mut budget, &mut dynamic);
        }
        family_aliases(src, files, removed, &mut budget);
    }
    sodium_options::stage_entity_rules(block_heads, move || {dynamic.install();install_steps();});
}
// Resolve names against the staged CEM files, using Horizon's native priority.
// EMF 3.3 uses temperate_* for adult main layers and shared baby fallbacks.
fn family_aliases(
    src: &ResourceSource,
    files: &mut BTreeMap<String, Resource>,
    removed: &BTreeSet<String>,
    budget: &mut u64,
) {
    let mut selected = BTreeMap::new();
    for root in [
        "assets/minecraft/emf/cem/",
        "assets/minecraft/optifine/cem/",
    ] {
        for path in src.list(root) {
            if path.ends_with(".jem") && !removed.contains(&path) {
                selected.insert(path.clone(), Resource::file(src.clone(), path));
            }
        }
        for (path, res) in files
            .range(root.to_owned()..)
            .take_while(|(p, _)| p.starts_with(root))
        {
            if path.ends_with(".jem") {
                selected.insert(path.clone(), res.clone());
            }
        }
    }
    if selected.is_empty() {
        return;
    }
    let view = ResourceSource::indexed(selected);
    let names = horizon_optifine::cem::files::jem_files(&view);
    let mut alias = |from: &str, to: &str| {
        if names.contains_key(to) {
            return;
        }
        let Some(original) = names.get(from).and_then(|v| v.first()) else {
            return;
        };
        let Some(stem) = original.strip_suffix(".jem") else {
            return;
        };
        let dest = format!("assets/minecraft/emf/cem/{to}");
        let mut entries = view.list(stem);
        entries.push(format!("{stem}.properties"));
        let mut generated = BTreeMap::new();
        for path in entries {
            let Some(rest) = path.strip_prefix(stem) else {
                continue;
            };
            if rest != ".properties"
                && rest != ".jem"
                && !rest
                    .strip_suffix(".jem")
                    .is_some_and(|n| n.parse::<u32>().is_ok_and(|x| x >= 2))
            {
                continue;
            }
            let target = format!("{dest}{rest}");
            if generated.contains_key(&target)
                || src.contains(&target)
                || files.contains_key(&target)
            {
                continue;
            }
            let res = if let Some(file) = files.get(&path) {
                file.clone()
            } else if src.contains(&path) {
                Resource::file(src.clone(), path.clone())
            } else {
                continue;
            };
            if rest.ends_with(".jem")
                && (to.ends_with("_no_hat")
                    || path.rsplit_once('/').map(|v| v.0) != target.rsplit_once('/').map(|v| v.0))
            {
                let Ok(b) = res.read_limited((*budget).min(4 << 20)) else {
                    return;
                };
                *budget -= b.len() as u64;
                let Some(mut m) = std::str::from_utf8(&b)
                    .ok()
                    .and_then(|s| Json::parse(s).ok())
                else {
                    return;
                };
                if fix_parts(src, &path, &target, &mut m, &mut 1024) {
                    let mut out = String::new();
                    encode(&m, &mut out);
                    if out.len() > 4 << 20 {
                        return;
                    }
                    generated.insert(target, Resource::bytes(out.into_bytes()));
                    continue;
                }
            }
            generated.insert(target, res);
        }
        files.extend(generated);
    };
    for animal in ["cow", "chicken", "pig"] {
        alias(&format!("temperate_{animal}"), animal);
        let baby = format!("{animal}_baby");
        let temperate = format!("temperate_{baby}");
        alias(&temperate, &baby);
        if animal != "cow" {
            continue;
        }
        let fallback = if names.contains_key(&baby) {
            &baby
        } else {
            &temperate
        };
        for climate in ["cold", "warm"] {
            alias(fallback, &format!("{climate}_{baby}"));
        }
    }
    for (source, destination) in [
        ("evocation_illager", "evoker"),
        ("vindication_illager", "vindicator"),
        ("villager", "villager_no_hat"),
        ("villager_baby", "villager_baby_no_hat"),
        ("zombie_villager", "zombie_villager_no_hat"),
        ("zombie_villager_baby", "zombie_villager_baby_no_hat"),
    ] {
        alias(source, destination);
    }
}

fn numbered(name: &str) -> bool {
    let stem = name.trim_end_matches(|c: char| c.is_ascii_digit());
    name[stem.len()..].parse::<u32>().is_ok_and(|n| n >= 2)
}

// A Properties object contains decoded strings. Escape them again when aliasing
// an ETF key so regexes, escaped separators and non-ASCII names survive.
fn escape(text: &str, key: bool, out: &mut String) {
    for c in text.chars() {
        match c {
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\\' => out.push_str("\\\\"),
            ' ' | ':' | '=' | '!' | '#' if key => {
                out.push('\\');
                out.push(c);
            }
            _ => out.push(c),
        }
    }
}

fn read_props(src: &ResourceSource, path: &str, budget: &mut u64) -> Option<Properties> {
    let b = src.read_limited(path, (*budget).min(64 << 10)).ok()?;
    *budget -= b.len() as u64;
    let text = String::from_utf8(b)
        .unwrap_or_else(|e| e.into_bytes().into_iter().map(char::from).collect());
    Some(Properties::parse(text.trim_start_matches('\u{feff}')))
}

fn variants(value: &str) -> Option<String> {
    let (neg, v) = value.strip_prefix('!').map_or(("", value), |v| ("!", v));
    if ["pattern:", "ipattern:", "regex:", "iregex:"]
        .iter()
        .any(|p| v.starts_with(p))
    {
        return Some(value.into());
    }
    let mut names = Vec::new();
    for word in v.split_whitespace() {
        if !word
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"_.-:/".contains(&b))
        {
            return None;
        }
        let key = if word.contains(':') {
            word.to_owned()
        } else {
            format!("minecraft:{word}")
        };
        names.push(key.replace('.', r"\."));
    }
    if names.len() == 1 {
        Some(format!("{neg}{}", names[0].replace(r"\.", ".")))
    } else if !names.is_empty() {
        Some(format!("{neg}regex:({})", names.join("|")))
    } else {
        None
    }
}

// Reuse the native selector and its per-mob cache. Unknown predicates must
// stay on a rule so an unsupported restriction cannot become a wildcard.
fn rules(
    src: &ResourceSource,
    path: &str,
    budget: &mut u64,
    dynamic: &mut sodium_rules::Rules,
) -> Option<Vec<u8>> {
    let mut props = read_props(src, path, budget)?;
    let name = path.rsplit('/').next()?.strip_suffix(".properties")?;
    let mut changes = BTreeMap::new();
    for (key, value) in &props.entries {
        let Some((head, n)) = key.split_once('.') else {
            continue;
        };
        if n.parse::<u32>().is_err() {
            continue;
        }
        let mut v = value.clone();
        let dest = match head {
            "biome" => format!("biomes.{n}"),
            "height" => format!("heights.{n}"),
            "block" | "blockSpawned" => format!("blocks.{n}"),
            "size" => format!("sizes.{n}"),
            "creeperCharged" | "creeper_charged" | "playerCreated" | "player_created" => {
                v = match value.to_ascii_lowercase().as_str() {
                    "true" | "1" => "1",
                    "false" | "0" => "0",
                    _ => continue,
                }
                .into();
                let tag = if head.starts_with("creeper") {
                    "powered"
                } else {
                    "PlayerCreated"
                };
                format!("nbt.{n}.{tag}")
            }
            "hiddenGene" => format!("nbt.{n}.HiddenGene"),
            "gene" => format!("nbt.{n}.MainGene"),
            "variant" | "variants" => {
                if sodium_rules::matches_type(value) {
                    continue;
                }
                let tag = match name {
                    "horse" | "tropical_fish" | "parrot" | "llama" | "trader_llama"
                        if value.parse::<i32>().is_ok() =>
                    {
                        "Variant"
                    }
                    "fox" | "mooshroom" => "Type",
                    _ => {
                        let Some(list) = variants(value) else {
                            continue;
                        };
                        v = list;
                        "variant"
                    }
                };
                format!("nbt.{n}.{tag}")
            }
            _ => continue,
        };
        if props.get(&dest).is_none() {
            changes.insert(key.clone(), (dest, v));
        }
    }
    let changed = !changes.is_empty();
    for entry in &mut props.entries {
        if let Some(pair) = changes.remove(&entry.0) {
            *entry = pair;
        }
    }
    if !dynamic.translate(&mut props) && !changed {
        return None;
    }
    encode_rules(&props)
}

fn encode_rules(props: &Properties) -> Option<Vec<u8>> {
    let mut text = String::new();
    for (k, v) in &props.entries {
        escape(k, true, &mut text);
        text.push('=');
        escape(v, false, &mut text);
        text.push('\n');
    }
    (text.len() <= 64 << 10).then(|| text.into_bytes())
}

fn extra_suffixes(src: &ResourceSource, primary: &str, budget: &mut u64) -> (Vec<String>, bool) {
    let mut suffixes = BTreeSet::new();
    for folder in ["optifine", "textures", "etf"] {
        let file = format!("assets/minecraft/{folder}/emissive.properties");
        if let Some(props) = read_props(src, &file, budget) {
            for key in ["entities.suffix.emissive", "suffix.emissive"] {
                if let Some(value) = props.get(key)
                    && !value.is_empty()
                    && value.len() <= 64
                    && !value.contains("..")
                    && value
                        .bytes()
                        .all(|c| c.is_ascii_alphanumeric() || b"_.-".contains(&c))
                {
                    suffixes.insert(format!("{value}.png"));
                }
            }
        }
    }
    if suffixes.is_empty() || enabled("etf_always_e") {
        suffixes.insert("_e.png".to_owned());
    }
    let skip_e = primary == "_e.png" && !suffixes.contains(primary);
    suffixes.remove(primary);
    (suffixes.into_iter().collect(), skip_e)
}

fn target_cem(src: &ResourceSource, from: &str, root: &str, rest: &str, base: &str) -> String {
    let standard = format!("{root}/{rest}");
    let Some((parent, _)) = rest.rsplit_once('/') else {
        return standard;
    };
    let Some(name) = base
        .strip_suffix(".jem")
        .or_else(|| base.strip_suffix(".properties"))
    else {
        return standard;
    };
    // EMF permits cow/cow2.jem beside cow/cow.jem. Move the whole family
    // together, including its rule file, for deeper custom subdirectories.
    let family = if numbered(name) {
        name.trim_end_matches(|c: char| c.is_ascii_digit())
    } else {
        name
    };
    if !src.contains(&format!("{from}{parent}/{family}.jem")) && !base.ends_with(".jem") {
        return standard;
    }
    if parent == family || parent == name {
        return standard;
    }
    if src.contains(&format!("{root}/{family}/{family}.jem")) {
        return standard;
    }
    format!("{root}/{base}")
}

// A part's own animations take precedence over its JPM. Copy only expressions
// that need per-JEM variants and leave geometry and the shared file untouched.
#[derive(Default)]
struct Plans {
    families: Families,
    shared: BTreeMap<String, Option<(usize, Json, bool)>>,
}

fn layer_name(to: &str) -> &str {
    let name = to.rsplit('/').next().unwrap_or(to);
    name.strip_suffix(".jem")
        .unwrap_or("")
        .trim_end_matches(|c: char| c.is_ascii_digit())
}

// Java EMF treats an absent numeric bone variable as zero. Adult and baby
// piglins can share a motion-only JPM, but only the adult has a jacket.
// Keep the original reference if a pack supplies that part or more JPMs.
fn vanilla_baby_jacket(to: &str, node: &Json) -> bool {
    fn scan(node: &Json, links: &mut u32) -> bool {
        match node {
            Json::Arr(a) => a.iter().all(|n| scan(n, links)),
            Json::Obj(o) => o.iter().all(|(k, v)| match k.as_str() {
                "part" | "id" => v.as_str() != Some("jacket"),
                "model" => {
                    *links += 1;
                    *links <= 1
                }
                "models" | "submodel" | "submodels" => scan(v, links),
                _ => true,
            }),
            _ => true,
        }
    }
    matches!(layer_name(to), "piglin_baby" | "zombified_piglin_baby") && scan(node, &mut 0)
}

impl Plans {
    fn inherit(
        &mut self,
        src: &ResourceSource,
        to: &str,
        model: &mut Json,
        budget: &mut u64,
        mut left: usize,
    ) -> bool {
        let no_jacket = vanilla_baby_jacket(to, model);
        let Json::Obj(obj) = model else { return false };
        let Some((_, Json::Arr(parts))) = obj.iter_mut().find(|(k, _)| k == "models") else {
            return false;
        };
        let mut changed = false;
        for part in parts {
            let Json::Obj(attrs) = part else { continue };
            if attrs.iter().any(|(k, _)| k == "animations") {
                continue;
            }
            let Some((_, Json::Str(name))) = attrs.iter().find(|(k, _)| k == "model") else {
                continue;
            };
            let Some(mut path) = horizon_optifine::resolve(to, name) else {
                continue;
            };
            if !src.contains(&path) && enabled("emf_legacy") {
                path = path.replacen("/optifine/cem/", "/mcpatcher/cem/", 1);
            }
            let Some((size, motion, jacket_only)) =
                self.shared.entry(path.clone()).or_insert_with(|| {
                    let bytes = src.read_limited(&path, (*budget).min(4 << 20)).ok()?;
                    *budget -= bytes.len() as u64;
                    let text = std::str::from_utf8(&bytes).ok()?;
                    let jacket_only = !text.contains("rule_index")
                        && !bytes.windows(3).any(|w| w.eq_ignore_ascii_case(b"nbt"));
                    if jacket_only && !text.contains("jacket.ry") {
                        return None;
                    }
                    let Json::Obj(fields) = Json::parse(text).ok()? else {
                        return None;
                    };
                    if jacket_only
                        && fields
                            .iter()
                            .any(|(k, _)| !matches!(k.as_str(), "credit" | "animations"))
                    {
                        return None;
                    }
                    let (_, a @ Json::Arr(_)) =
                        fields.into_iter().find(|(k, _)| k == "animations")?
                    else {
                        return None;
                    };
                    Some((bytes.len(), a, jacket_only))
                })
            else {
                continue;
            };
            if *size > left || (*jacket_only && !no_jacket) {
                continue;
            }
            left -= *size;
            attrs.push(("animations".into(), motion.clone()));
            if *jacket_only {
                // Only replace a complete variable inside the per-model copy.
                animations(part, &mut |value| {
                    *value = expression(value, &mut Calls::new(), None, Some(("jacket.ry", "0")));
                });
            }
            changed = true;
        }
        changed
    }
}

fn model(
    src: &ResourceSource,
    path: &str,
    to: &str,
    budget: &mut u64,
    pending: &mut Plans,
) -> Option<Vec<u8>> {
    let bytes = src.read_limited(path, (*budget).min(4 << 20)).ok()?;
    *budget -= bytes.len() as u64;
    // Horizon's parser preserves animation assignment order and accepts Gson syntax.
    let mut model = Json::parse(std::str::from_utf8(&bytes).ok()?).ok()?;
    let mut changed = fix_parts(src, path, to, &mut model, &mut 1024);
    if enabled("emf_animations") && to.ends_with(".jem") {
        changed |= pending.inherit(src, to, &mut model, budget, (4 << 20) - bytes.len());
    }
    let mut calls = Calls::new();
    let mut indexed = false;
    animations(&mut model, &mut |expr| {
        indexed |= expr.contains("rule_index");
        let fixed = expression(expr, &mut calls, None, None);
        if *expr != fixed {
            *expr = fixed;
            changed = true;
        }
    });
    if (indexed || !calls.is_empty())
        && let Some(name) = to.strip_suffix(".jem")
    {
        let stem = if numbered(name) {
            name.trim_end_matches(|c: char| c.is_ascii_digit())
        } else {
            name
        };
        let id = name[stem.len()..].parse().unwrap_or(1);
        pending
            .families
            .entry(stem.to_owned())
            .or_default()
            .insert(id, (calls, indexed));
    }
    if !changed {
        return None;
    }
    let mut out = String::with_capacity(bytes.len());
    encode(&model, &mut out);
    (out.len() <= 4 << 20).then(|| out.into_bytes())
}

fn encode(node: &Json, out: &mut String) {
    match node {
        Json::Null => out.push_str("null"),
        Json::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
        Json::Num(n) => out.push_str(&if n.is_finite() {
            n.to_string()
        } else {
            "null".into()
        }),
        Json::Str(s) => out.push_str(&serde_json::to_string(s).unwrap()),
        Json::Obj(fields) => {
            out.push('{');
            for (i, (k, v)) in fields.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                out.push_str(&serde_json::to_string(k).unwrap());
                out.push(':');
                encode(v, out);
            }
            out.push('}');
        }
        Json::Arr(items) => {
            out.push('[');
            for (i, v) in items.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                encode(v, out);
            }
            out.push(']');
        }
    }
}

// Resolve references against the original file before relocating the model.
// A relative reference can ascend a pack directory, never the asset namespace.
fn reference(src: &ResourceSource, path: &str, to: &str, value: &str, ext: &str) -> Option<String> {
    let mut file = value.replace('\\', "/");
    if file.is_empty() || file.contains('\0') {
        return None;
    }
    if !file.ends_with(ext) {
        file.push_str(ext);
    }
    let mut resolved = horizon_optifine::resolve(path, &file).filter(|p| src.contains(p));
    if resolved.is_none() && !file.contains(':') {
        let mut parts: Vec<_> = path.rsplit_once('/')?.0.split('/').collect();
        for part in file.split('/') {
            match part {
                "." => continue,
                ".." if parts.len() > 2 => {
                    parts.pop();
                }
                ".." | "" => return None,
                _ => parts.push(part),
            }
        }
        let candidate = parts.join("/");
        if horizon_optifine::valid(&candidate) && src.contains(&candidate) {
            resolved = Some(candidate);
        }
    }
    let resolved = resolved?;
    let (ns, tail) = resolved.strip_prefix("assets/")?.split_once('/')?;
    let dest = if path.contains("/mcpatcher/cem/") {
        tail.replacen("mcpatcher/cem/", "optifine/cem/", 1)
    } else {
        tail.to_owned()
    };
    let normal = format!("{ns}:{dest}");
    if horizon_optifine::resolve(to, value) == horizon_optifine::resolve(to, &normal) {
        return None;
    }
    Some(normal)
}

fn animations(node: &mut Json, edit: &mut impl FnMut(&mut String)) {
    match node {
        Json::Obj(obj) => {
            for (k, v) in obj {
                match (k.as_str(), v) {
                    ("animations", Json::Arr(groups)) => {
                        for group in groups {
                            if let Json::Obj(entries) = group {
                                for (_, value) in entries {
                                    if let Json::Str(text) = value {
                                        edit(text);
                                    }
                                }
                            }
                        }
                    }
                    ("models" | "submodels" | "submodel", children) => animations(children, edit),
                    _ => {}
                }
            }
        }
        Json::Arr(arr) => {
            for n in arr {
                animations(n, edit)
            }
        }
        _ => {}
    }
}

// Preserve the native water test in dry variants. Only exposed mobs need a
// second animation variant, selected by the same bounded model-rule adapter.
const WET: &str = "is_wet";
type Calls = BTreeMap<String, (String, String)>;

// Read nbt(path, test) as raw arguments. Patterns may contain their own parentheses.
fn nbt_args(s: &str) -> Option<(usize, &str, &str)> {
    let (path, rest) = s.trim_start().strip_prefix('(')?.split_once(',')?;
    let path = path.trim();
    if path.len() > 256
        || path.split('.').any(str::is_empty)
        || path.contains(['(', ')', '\n', '\r'])
    {
        return None;
    }
    let mut depth = 0;
    let mut escaped = false;
    for (i, ch) in rest.char_indices() {
        if escaped {
            escaped = false;
            continue;
        }
        match ch {
            '\\' => escaped = true,
            '(' => depth += 1,
            ')' if depth == 0 => {
                let test = rest[..i].trim();
                if test.is_empty() || test.len() > 1024 || test.contains(['\n', '\r']) {
                    return None;
                }
                return Some((s.len() - rest.len() + i + 1, path, test));
            }
            ')' => depth -= 1,
            _ => {}
        }
    }
    None
}

fn native_flag(path: &str, test: &str) -> Option<String> {
    let field = match path {
        "OnGround" => "is_on_ground",
        "Glowing" => "is_glowing",
        "IsBaby" => "is_child",
        "Sitting" => "is_sitting",
        "LeftHanded" => "!is_right_handed",
        _ => return None,
    };
    let value = match test.strip_prefix('!').unwrap_or(test) {
        "1" | "1b" | "true" | "raw:1b" => true,
        "0" | "0b" | "false" | "raw:0b" => false,
        _ => return None,
    };
    Some(if value != test.starts_with('!') {
        format!("({field})")
    } else {
        format!("(!({field}))")
    })
}

// A JEM can use both authored model rules and animation predicates. Keep the
// author's order and weighted picks, then subdivide each pick by its NBT tests.
type Families = BTreeMap<String, BTreeMap<u32, (Calls, bool)>>;

fn expand_family(
    src: &ResourceSource,
    files: &mut BTreeMap<String, Resource>,
    stem: &str,
    pending: BTreeMap<u32, (Calls, bool)>,
    budget: &mut u64,
    dynamic: &mut sodium_rules::Rules,
) -> Option<()> {
    use horizon_optifine::{RangeList, random::MAX_INDEX};
    let exists = |name: &str| files.contains_key(name) || src.contains(name);
    let mut read = |name: &str, max: u64| {
        let limit = max.min(*budget);
        let bytes = match files.get(name) {
            Some(res) => res.read_limited(limit).ok()?,
            None => src.read_limited(name, limit).ok()?,
        };
        *budget -= bytes.len() as u64;
        Some(bytes)
    };
    let key = format!("{stem}.properties");
    let mut rules = BTreeMap::<u32, Vec<(String, String)>>::new();
    let mut extended = false;
    if exists(&key) {
        let bytes = read(&key, 64 << 10)?;
        let props = Properties::parse(
            std::str::from_utf8(&bytes)
                .ok()?
                .trim_start_matches('\u{feff}'),
        );
        for (k, v) in props.entries {
            let (head, tail) = k.split_once('.')?;
            let group = tail.split('.').next()?;
            let n: u32 = group.parse().ok()?;
            if n == 0 || group.starts_with('0') {
                return None;
            }
            // Horizon already computes the simple rule_index cases at render time.
            extended |= match head {
                "models" | "weights" => false,
                "blocks" => v.contains("sodium_options:") || v.contains('!'),
                "nbt" => !matches!(
                    &tail[group.len()..],
                    ".sleeping_pos" | ".Pumpkin" | ".HasNectar"
                ),
                _ => true,
            };
            rules.entry(n).or_default().push((k, v));
        }
        if rules.is_empty() || rules.len() > 64 || !enabled("emf_variants") {
            return None;
        }
    }
    if pending.len() > 16 {
        return None;
    }
    let mut calls = Calls::new();
    for (tests, _) in pending.values() {
        calls.extend(tests.clone());
    }
    // shortcut: keep native selection if the cross product would exceed the pack limits.
    if calls.len() > 3 || (!extended && calls.is_empty()) {
        return None;
    }
    let mut seen = BTreeSet::new();
    for (path, test) in calls.values() {
        if !seen.insert(path) {
            return None;
        }
        horizon_optifine::cit::ValueTest::parse(test)?;
    }
    let path = |id| {
        if id == 1 {
            format!("{stem}.jem")
        } else {
            format!("{stem}{id}.jem")
        }
    };
    let mut models = BTreeMap::new();
    let mut left = 4_u64 << 20;
    for &id in pending.keys() {
        let bytes = read(&path(id), left)?;
        left -= bytes.len() as u64;
        models.insert(id, Json::parse(std::str::from_utf8(&bytes).ok()?).ok()?);
    }
    let mut ids = BTreeSet::new();
    let mut groups = Vec::new();
    for (n, entries) in rules {
        let list = &entries.iter().find(|(k, _)| *k == format!("models.{n}"))?.1;
        let mut choices = Vec::new();
        for (lo, hi) in RangeList::parse(list)?.0 {
            if lo < 1 || hi as u32 > MAX_INDEX || lo > hi || hi - lo >= 256 {
                return None;
            }
            choices.extend(lo as u32..=hi as u32);
            if choices.len() > 256 {
                return None;
            }
        }
        if choices.is_empty() {
            return None;
        }
        ids.extend(choices.iter().copied());
        groups.push((n, entries, choices));
    }
    groups.push((0, Vec::new(), vec![1])); // No authored rule matched.
    let mut generated = BTreeMap::new();
    let mut assigned = BTreeMap::new();
    let mut next = 2;
    let mut out = Properties {
        entries: Vec::new(),
    };
    let mut number = 0;
    let mut size = 0u64;
    for (n, entries, choices) in groups {
        let tests: Vec<_> = calls
            .iter()
            .enumerate()
            .filter(|(_, (c, _))| {
                choices
                    .iter()
                    .any(|id| pending.get(id).is_some_and(|(set, _)| set.contains_key(*c)))
            })
            .collect();
        for mask in (0..1usize << tests.len()).rev() {
            number += 1;
            let mut selected = Vec::new();
            for &id in &choices {
                let Some((set, indexed)) = pending.get(&id) else {
                    selected.push(id.to_string());
                    continue;
                };
                let index = if *indexed { n } else { 0 };
                let mut bits = 0u8;
                for (i, (bit, (call, _))) in tests.iter().enumerate() {
                    if mask & (1 << i) != 0 && set.contains_key(*call) {
                        bits |= 1 << bit;
                    }
                }
                if let Some(pick) = assigned.get(&(id, index, bits)) {
                    selected.push(format!("{pick}"));
                    continue;
                }
                let pick = if index == 0 && bits == 0 {
                    id
                } else {
                    while next <= MAX_INDEX && (ids.contains(&next) || exists(&path(next))) {
                        next += 1;
                    }
                    if next > MAX_INDEX {
                        return None;
                    }
                    next += 1;
                    next - 1
                };
                if generated.len() >= 16 {
                    return None;
                }
                let mut variant = models.get(&id)?.clone();
                animations(&mut variant, &mut |expr| {
                    let mut exposed = false;
                    for (i, call) in calls.keys().enumerate() {
                        if call == WET {
                            exposed = bits & (1 << i) != 0;
                        } else if expr.contains(call) {
                            *expr = expr.replace(
                                call,
                                if bits & (1 << i) != 0 {
                                    "true"
                                } else {
                                    "false"
                                },
                            );
                        }
                    }
                    if *indexed || exposed {
                        *expr = expression(
                            expr,
                            &mut Calls::new(),
                            indexed.then_some(index),
                            exposed.then_some((WET, "true")),
                        );
                    }
                });
                let mut text = String::new();
                encode(&variant, &mut text);
                size += text.len() as u64;
                if size > (*budget).min(4 << 20) {
                    return None;
                }
                generated.insert(path(pick), Resource::bytes(text.into_bytes()));
                assigned.insert((id, index, bits), pick);
                selected.push(pick.to_string());
            }
            out.entries
                .push((format!("models.{number}"), selected.join(" ")));
            for (k, v) in &entries {
                let (head, tail) = k.split_once('.')?;
                if head == "models" {
                    continue;
                }
                let suffix = tail.find('.').map_or("", |i| &tail[i..]);
                if head == "nbt"
                    && tests
                        .iter()
                        .any(|(_, (_, (path, _)))| suffix.strip_prefix('.') == Some(path.as_str()))
                {
                    return None;
                }
                out.entries
                    .push((format!("{head}.{number}{suffix}"), v.clone()));
            }
            for (i, (_, (call, (tag, test)))) in tests.iter().enumerate() {
                if mask & (1 << i) != 0 {
                    let key = if call.as_str() == WET {
                        format!("sodium_options:in_rain.{number}")
                    } else {
                        format!("nbt.{number}.{tag}")
                    };
                    out.entries.push((key, test.clone()));
                }
            }
        }
    }
    dynamic.translate(&mut out);
    let bytes = encode_rules(&out)?;
    *budget -= size;
    files.extend(generated);
    files.insert(key, Resource::bytes(bytes));
    Some(())
}

// Legacy EMF names are case insensitive for functions, but part ids are not.
fn expression(
    text: &str,
    calls: &mut Calls,
    index: Option<u32>,
    replace: Option<(&str, &str)>,
) -> String {
    let mut out = String::with_capacity(text.len());
    let mut i = 0;
    while i < text.len() {
        let start = i;
        while i < text.len()
            && (text.as_bytes()[i].is_ascii_alphanumeric()
                || matches!(text.as_bytes()[i], b'_' | b'.' | b':'))
        {
            i += 1;
        }
        if i == start {
            let ch = text[i..].chars().next().unwrap();
            out.push(ch);
            i += ch.len_utf8();
            continue;
        }
        let raw = &text[start..i];
        if text[i..].trim_start().starts_with('(') {
            let name = raw.to_ascii_lowercase();
            if name == "nbt"
                && let Some((len, key, value)) = nbt_args(&text[i..])
            {
                i += len;
                if let Some(flag) = native_flag(key, value) {
                    out.push_str(&flag);
                } else {
                    let call = &text[start..i];
                    if calls.len() <= 3 {
                        calls.insert(call.to_owned(), (key.to_owned(), value.to_owned()));
                    }
                    out.push_str(call);
                }
                continue;
            }
            out.push_str(match name.as_str() {
                "easein" => "easeinsine",
                "easeout" => "easeoutsine",
                "easeinout" => "easeinoutsine",
                "cubiceasein" => "easeincubic",
                "cubiceaseout" => "easeoutcubic",
                "cubiceaseinout" => "easeinoutcubic",
                "quadraticbezier" => "quadbezier",
                "hermiteinterpolation" => "hermite",
                _ => &name,
            });
        } else if let Some((key, value)) = replace
            && raw == key
        {
            out.push_str(value);
        } else if raw == "rule_index"
            && let Some(n) = index
        {
            out.push_str(&n.to_string());
        } else {
            out.push_str(match raw {
                "is_agressive" | "is_aggresive" | "is_agresive" => "is_aggressive",
                "is_riden" => "is_ridden",
                "frame_count" => "frame_counter",
                WET => {
                    calls
                        .entry(WET.to_owned())
                        .or_insert_with(|| ("@rain".into(), "true".into()));
                    WET
                }
                "PI" => "pi",
                "NaN" => "nan",
                _ => raw,
            });
        }
    }
    out
}

fn fix_parts(
    src: &ResourceSource,
    path: &str,
    to: &str,
    node: &mut Json,
    strips: &mut usize,
) -> bool {
    let mut changed = false;
    match node {
        Json::Obj(obj) => {
            if !enabled("emf_animations") {
                let len = obj.len();
                obj.retain(|(k, _)| k != "animations");
                changed |= len != obj.len();
            }
            if let Some(i) = obj
                .iter()
                .position(|(k, v)| k == "sprites" && matches!(v, Json::Arr(_)))
            {
                let (_, Json::Arr(sprites)) = obj.remove(i) else {
                    unreachable!()
                };
                let attr = |name: &str| {
                    obj.iter()
                        .find(|(k, _)| k == name)
                        .and_then(|(_, v)| v.as_str())
                        .unwrap_or("")
                };
                let (invert, mirror) = (attr("invertAxis"), attr("mirrorTexture"));
                let boxes: Vec<_> = sprites
                    .into_iter()
                    .filter_map(|item| sprite(item, invert, mirror, strips))
                    .flatten()
                    .collect();
                if !boxes.is_empty() {
                    if let Some((_, Json::Arr(list))) = obj.iter_mut().find(|(k, _)| k == "boxes") {
                        list.extend(boxes);
                    } else {
                        obj.push(("boxes".into(), Json::Arr(boxes)));
                    }
                    changed = true;
                }
            }
            for (k, v) in obj.iter_mut() {
                match (k.as_str(), v) {
                    ("part", Json::Str(part)) => {
                        let name = match (layer_name(to), part.as_str()) {
                            ("villager_baby" | "villager_baby_no_hat", "bodywear") => "bb_main",
                            ("villager_no_hat", "bodywear") => "jacket",
                            (
                                "villager_no_hat" | "villager_baby" | "villager_baby_no_hat",
                                "headwear2",
                            ) => "hat_rim",
                            _ => continue,
                        };
                        *part = name.into();
                        changed = true;
                    }
                    (field @ ("model" | "texture"), Json::Str(value))
                        if enabled("emf_flip") || path != to =>
                    {
                        let ext = if field == "model" { ".jpm" } else { ".png" };
                        if let Some(new) = reference(src, path, to, value, ext) {
                            *value = new;
                            changed = true;
                        }
                    }
                    ("models" | "submodel" | "submodels", part) => {
                        changed |= fix_parts(src, path, to, part, strips)
                    }
                    _ => {}
                }
            }
        }
        Json::Arr(parts) => {
            for part in parts {
                changed |= fix_parts(src, path, to, part, strips);
            }
        }
        _ => {}
    }
    changed
}

// Front and back use the whole sprite. A pair of edge faces per row/column
// lets Horizon's texture alpha expose the edges inside a cutout, even on reload.
fn sprite(s: Json, invert: &str, mirror: &str, strips: &mut usize) -> Option<Vec<Json>> {
    let Json::Obj(mut fields) = s else {
        return None;
    };
    let values = |key: &str| fields.iter().find(|(k, _)| k == key)?.1.as_array();
    let [
        Json::Num(a),
        Json::Num(b),
        Json::Num(c),
        Json::Num(w),
        Json::Num(h),
        Json::Num(d),
    ] = values("coordinates")?
    else {
        return None;
    };
    let [Json::Num(x), Json::Num(y)] = values("textureOffset")? else {
        return None;
    };
    let (a, b, c, w, h, d, x, y) = (*a, *b, *c, *w, *h, *d, *x, *y);
    if w <= 0. || h <= 0. || ![a, b, c, w, h, d, x, y].into_iter().all(f64::is_finite) {
        return None;
    }
    let arr = |v: [f64; 4]| Json::Arr(v.into_iter().map(Json::Num).collect());
    let u = |i: f64| {
        if mirror.contains('u') {
            x + w - i
        } else {
            x + i
        }
    };
    let v = |i: f64| {
        if mirror.contains('v') {
            y + h - i
        } else {
            y + i
        }
    };
    fields.retain(|(k, _)| k != "textureOffset");
    fields.push(("uvNorth".into(), arr([u(0.), v(0.), u(w), v(h)])));
    fields.push(("uvSouth".into(), arr([u(w), v(0.), u(0.), v(h)])));
    let mut result = Vec::new();
    // shortcut: keep perimeter UVs for very large, fractional or inflated sprites.
    if w.fract() == 0.
        && h.fract() == 0.
        && w + h <= (*strips).min(128) as f64
        && !fields
            .iter()
            .any(|(k, _)| k.starts_with("sizeAdd") || k == "sizesAdd")
    {
        *strips -= (w + h) as usize;
        let mut side = |coords: [f64; 6], face1: &str, face2: &str, uv: [f64; 4]| {
            result.push(Json::Obj(vec![
                (
                    "coordinates".into(),
                    Json::Arr(coords.into_iter().map(Json::Num).collect()),
                ),
                (face1.to_owned(), arr(uv)),
                (face2.to_owned(), arr(uv)),
            ]));
        };
        for i in 0..w as usize {
            let i = i as f64;
            let dx = if invert.contains('x') { w - 1. - i } else { i };
            side(
                [a + dx, b, c, 1., h, d],
                "uvWest",
                "uvEast",
                [u(i), v(0.), u(i + 1.), v(h)],
            );
        }
        for i in 0..h as usize {
            let i = i as f64;
            let dy = if invert.contains('y') { h - 1. - i } else { i };
            side(
                [a, b + dy, c, w, 1., d],
                "uvUp",
                "uvDown",
                [u(0.), v(i), u(w), v(i + 1.)],
            );
        }
    } else {
        for (key, uv) in [
            ("uvUp", [u(0.), v(0.), u(w), v(1.)]),
            ("uvDown", [u(0.), v(h - 1.), u(w), v(h)]),
            ("uvWest", [u(0.), v(0.), u(1.), v(h)]),
            ("uvEast", [u(w - 1.), v(0.), u(w), v(h)]),
        ] {
            fields.push((key.into(), arr(uv)));
        }
    }
    result.push(Json::Obj(fields));
    Some(result)
}
