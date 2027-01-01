//! Native audio effects and movement layers. No raw game references escape the frame.
use crate::features::{enabled, number};
use glam::{DVec3, IVec3};
use mod_api::{ClientHost, SoundPlay, SoundSource as Source};
use serde_json::Value;
use std::sync::{LazyLock, Mutex};

// The state palette carries the native step sound. Classify it once, including
// modded blocks that share a vanilla sound set. Defaults remain live controls.
#[derive(Clone, Copy, Default)]
pub struct Material {
    full: bool,
    occlusion: Option<f32>,
    reflection: Option<f32>,
}
pub fn material(name: &str, step: &str, full: bool) -> Material {
    let id = name.trim_start_matches("minecraft:");
    let kind = step
        .trim_start_matches("minecraft:block.")
        .trim_end_matches(".step");
    let (occlusion, reflection) = match id {
        "air" | "cave_air" | "void_air" | "bubble_column" | "light" | "short_grass"
        | "tall_grass" | "fire" | "soul_fire" | "torch" | "wall_torch" | "vine" => {
            (Some(0.), Some(0.))
        }
        "water" => (Some(0.25), Some(0.)),
        "lava" => (Some(0.75), Some(0.)),
        "jukebox" => (Some(0.), Some(0.4)),
        _ if id.ends_with("_leaves") => (None, Some(0.1)),
        _ => match kind {
            "stone" | "netherite_block" | "tuff" | "amethyst_block" | "basalt" | "calcite"
            | "bone_block" | "deepslate" | "deepslate_bricks" | "deepslate_tiles"
            | "polished_deepslate" | "nether_bricks" => (None, Some(1.5)),
            "netherrack" | "nether_gold_ore" | "nether_ore" | "nylium" => (None, Some(1.1)),
            "metal" | "copper" => (None, Some(1.25)),
            "wood" | "stem" => (None, Some(0.4)),
            "grass" | "gravel" => (None, Some(0.3)),
            "wool" => (Some(1.5), Some(0.1)),
            "glass" => (Some(0.1), Some(0.75)),
            "moss" => (Some(0.75), Some(0.1)),
            "moss_carpet" => (Some(0.1), Some(0.1)),
            "honey_block" => (Some(0.5), Some(0.1)),
            "sand" | "soul_sand" | "mud" | "soul_soil" | "slime_block" => (None, Some(0.2)),
            "snow" => (Some(0.1), Some(0.15)),
            "powder_snow" => (Some(0.1), Some(0.)),
            "ladder" | "scaffolding" | "amethyst_cluster" | "chain" | "vine"
            | "pointed_dripstone" | "lily_pad" => (Some(0.), None),
            "sponge" | "wet_sponge" => (Some(1.5), Some(0.1)),
            "sculk" => (Some(1.25), Some(0.1)),
            "copper_grate" => (Some(0.1), None),
            _ => (None, None),
        },
    };
    Material {
        full,
        occlusion,
        reflection,
    }
}
type Lookup = Box<dyn Fn([i32; 3]) -> u32 + Sync + Send>;
#[derive(Default)]
struct Scene {
    lookup: Option<Lookup>,
    states: Vec<(String, Material)>,
    eye: DVec3,
    feet: DVec3,
    sprint: bool,
    grounded: bool,
    flying: bool,
    boots: &'static str,
    room: Option<[f32; 3]>,
    bounce_lines: Vec<mod_api::WorldLine>,
    bounce_time: Option<std::time::Instant>,
    direct_lines: Vec<mod_api::WorldLine>,
    direct_time: Option<std::time::Instant>,
    queued: Vec<(SoundPlay, u32)>,
    rng: u32,

    air_peak: Option<f64>,
    initialized: bool,
}
static WORLD: LazyLock<Mutex<Scene>> = LazyLock::new(Default::default);
static TRACE: LazyLock<bool> = LazyLock::new(|| std::env::var_os("SODIUM_AUDIO_TRACE").is_some());
fn percent(key: &str) -> f32 {
    number(key) as f32 / 100.
}
fn scene() -> std::sync::MutexGuard<'static, Scene> {
    WORLD.lock().unwrap_or_else(|e| e.into_inner())
}
pub fn clear() {
    let _ = voicechat_engine::mix::take_sends(false, false);
    *scene() = Scene::default();
}
pub fn needs_states() -> bool {
    scene().states.is_empty()
}
pub fn states(states: Vec<(String, Material)>) {
    scene().states = states;
}
pub fn snapshot(
    eye: [f64; 3],
    feet: [f64; 3],
    sprint: bool,
    ground: bool,
    flying: bool,
    lookup: Lookup,
) {
    let mut w = scene();
    let pos = DVec3::from(feet);
    let delta = pos - w.feet;
    let same = w.initialized && delta.length_squared() < 16.0;
    if !same || w.flying {
        w.air_peak = None;
    }
    w.lookup = Some(lookup);
    w.eye = eye.into();
    w.feet = pos;
    w.sprint = sprint;
    w.room = None;
    w.flying = flying;
    if same && enabled("presence_footsteps") && !flying {
        if !ground && delta.y.abs() > 0.02 {
            w.air_peak = Some(w.air_peak.unwrap_or(pos.y - delta.y).max(pos.y));
        }
        if w.grounded && !ground && delta.y > 0.12 {
            let floor = w.at(pos - DVec3::Y * (delta.y + 0.12)).0.to_owned();
            w.layers(
                &floor,
                "",
                "jump",
                Source::Players,
                feet,
                "pf_self",
                0.12,
                false,
            );
        } else if ground
            && !w.grounded
            && let Some(peak) = w.air_peak.take()
            && peak - pos.y > 0.24
        {
            let floor = w.at(pos - DVec3::Y * 0.12).0.to_owned();
            let height = peak - pos.y;
            w.layers(
                &floor,
                "",
                "land",
                Source::Players,
                feet,
                "pf_self",
                0.15 + (height as f32 * 0.02).clamp(0., 0.16),
                false,
            );
        }
    } else {
        w.air_peak = None;
    }
    w.grounded = ground;
    w.initialized = true;
}
impl Scene {
    fn at(&self, pos: DVec3) -> (&str, Material) {
        self.block(pos.floor().as_ivec3())
    }
    fn block(&self, p: IVec3) -> (&str, Material) {
        self.lookup
            .as_ref()
            .and_then(|get| self.states.get(get(p.to_array()) as usize))
            .map(|(s, f)| (s.as_str(), *f))
            .unwrap_or((
                "minecraft:air",
                Material {
                    full: true,
                    occlusion: Some(0.),
                    reflection: Some(0.),
                },
            ))
    }
    fn surface(&self, p: IVec3) -> (f32, f32) {
        let (_, material) = self.block(p);
        let full = material.full;
        let occlusion = material.occlusion.unwrap_or_else(|| percent("spr_occ"));
        let reflect = material
            .reflection
            .unwrap_or_else(|| percent("spr_reflect"));
        let fraction = if full { 1. } else { percent("spr_partial") };
        (occlusion * fraction, reflect * fraction)
    }
    // Visit crossed voxels in order. Return first reflecting face and total absorption.
    fn cast(&self, origin: DVec3, dir: DVec3, limit: f64, reflect: bool) -> (f32, f32, usize, f64) {
        let mut p = origin.floor().as_ivec3();
        let step = dir.signum().as_ivec3();
        let inv = dir.abs().max(DVec3::splat(1e-12)).recip();
        let mut side = ((p.as_dvec3() + step.max(IVec3::ZERO).as_dvec3()) - origin).abs() * inv;
        for i in 0..3 {
            if dir[i].abs() < 1e-12 {
                side[i] = f64::INFINITY;
            }
        }
        let end = (origin + dir * limit).floor().as_ivec3();
        let mut sum = 0.;
        let mut hits = 0;
        let max = number("spr_maxocc") as f32;
        let steps = number("spr_maxray");
        loop {
            let a = if side.x < side.y && side.x < side.z {
                0
            } else if side.y < side.z {
                1
            } else {
                2
            };
            let t = side[a];
            if t >= limit {
                break;
            }
            side[a] += inv[a];
            p[a] += step[a];
            if !reflect && p == end {
                break;
            }
            let (occ, r) = self.surface(p);
            if reflect && r > 0.01 {
                return (0., r, a, t);
            }
            if occ > 0. {
                sum += occ;
                hits += 1;
                if sum >= max || hits >= steps {
                    break;
                }
            }
        }
        (sum.min(max), 0., 0, limit)
    }
    fn obstruction(&self, source: DVec3) -> f32 {
        let test = |from: DVec3| {
            let d = from - self.eye;
            self.cast(self.eye, d.normalize_or_zero(), d.length(), false)
                .0
        };
        let mut occ = test(source);
        let v = percent("spr_variation") as f64;
        if occ > 0. && v > 0. && !enabled("spr_strict") {
            for x in [-v, v] {
                for y in [-v, v] {
                    for z in [-v, v] {
                        occ = occ.min(test(source + DVec3::new(x, y, z)));
                        if occ <= 0. {
                            return 0.;
                        }
                    }
                }
            }
        }
        occ
    }
    fn environment(&mut self) -> [f32; 3] {
        if let Some(r) = self.room {
            return r;
        }
        let mut r = [0f32; 3];
        let debug = enabled("spr_bounces_view");
        if debug {
            self.bounce_lines.clear();
            self.bounce_time = Some(std::time::Instant::now());
        }
        let rays = number("spr_rays");
        let depth = number("spr_bounces");
        for i in 0..rays {
            let y = (i as f64 + 0.5) * 2. / rays as f64 - 1.;
            let h = (1. - y * y).sqrt();
            let (sin, cos) = (i as f64 * 2.399963229728653).sin_cos();
            let mut dir = DVec3::new(cos * h, y, sin * h);
            let mut point = self.eye;
            let mut power = 1.;
            let mut path = 0.;
            for bounce_index in 0..depth {
                let (_, bounce, a, d) = self.cast(point, dir, 32., true);
                if debug
                    && self.bounce_lines.len() < 2048
                    && point.distance_squared(self.eye) <= 1024.
                {
                    let color = if bounce == 0. {
                        0xffff3333
                    } else if bounce_index == 0 {
                        0xff55ff55
                    } else {
                        0xff5555ff
                    };
                    self.bounce_lines.push(mod_api::WorldLine::new(
                        point.to_array(),
                        (point + dir * d).to_array(),
                        color,
                        1.5,
                        mod_api::WorldDepth::Tested,
                    ));
                }
                if bounce == 0. {
                    break;
                }
                point += dir * (d - 0.0001).max(0.);
                dir[a] = -dir[a];
                path += d;
                power *= bounce.min(0.98);
                // Java skips early reflections shorter than this path.
                if path + point.distance(self.eye) < number("spr_fade") as f64 {
                    continue;
                }
                let width = path as f32 * 1.5;
                let weight = power / (1. + path as f32 * 0.035);
                let size = ((width - 5.) / 18.).clamp(0., 2.);
                r[0] += weight * (1. - size).max(0.);
                r[1] += weight * (1. - (size - 1.).abs());
                r[2] += weight * (size - 1.).max(0.);
                if power < 0.012 {
                    break;
                }
            }
        }
        r = r.map(|x| x / rays as f32);
        self.room = Some(r);
        r
    }
    fn direct_path(&self, pos: DVec3, d: f32) -> (f32, f32, f32, f32) {
        let occ = self.obstruction(pos);
        let underwater = matches!(
            self.at(self.eye).0,
            "minecraft:water" | "minecraft:bubble_column"
        );
        let water = if underwater { percent("spr_water") } else { 0. };
        let trans = (-3. * percent("spr_absorb") * occ).exp();
        let highs = trans * (1. - water) * (-0.007 * d * percent("spr_air")).exp();
        (occ, trans.powf(0.1), 350. + 19650. * highs.sqrt(), highs)
    }
    fn voice_path(&self, pos: DVec3) -> Option<(f32, f32)> {
        let d = pos.distance(self.eye) as f32;
        if !d.is_finite() || d > number("spr_range") as f32 {
            return None;
        }
        let (_, gain, cutoff, _) = self.direct_path(pos, d);
        if gain == 1. && cutoff > 18000. {
            return None;
        }
        Some((gain, cutoff))
    }
    fn filter(&mut self, s: &mut SoundPlay) {
        if !enabled("sound_physics")
            || s.relative
            || matches!(s.source, Source::Voice | Source::Ui | Source::Music)
            || (s.source == Source::Ambient && !enabled("spr_ambient"))
        {
            return;
        }
        let pos = DVec3::from(s.position);
        let d = pos.distance(self.eye) as f32;
        if !d.is_finite() || d > number("spr_range") as f32 {
            return;
        }
        let (occ, direct, cutoff, highs) = self.direct_path(pos, d);
        if enabled("spr_occlusion_view") && d > 0.01 && d <= 32. {
            let now = std::time::Instant::now();
            if self.direct_time.is_none_or(|t| t.elapsed().as_secs() >= 2)
                || self.direct_lines.len() >= 128
            {
                self.direct_lines.clear();
            }
            self.direct_time = Some(now);
            let color = if occ <= 0. {
                0xff55ff55
            } else if occ < 1. {
                0xffffff55
            } else {
                0xffff5555
            };
            self.direct_lines.push(mod_api::WorldLine::new(
                pos.to_array(),
                (self.eye - DVec3::Y * 0.1).to_array(),
                color,
                2.,
                mod_api::WorldDepth::ThroughWalls,
            ));
        }
        let fx = &mut s.effects;
        fx.direct *= direct;
        fx.lowpass = fx.lowpass.min(cutoff);
        // SoundPlay does not expose the sampled file's attenuation radius.
        let radius = 16. * s.volume.max(1.) * percent("spr_distance");
        let gain = percent("spr_gain") * (1. - d / radius).max(0.);
        let [room, hall, cave] = self.environment().map(|x| (x * gain).min(0.88));
        fx.room = fx.room.max(room);
        fx.hall = fx.hall.max(hall);
        fx.cavern = fx.cavern.max(cave);
        fx.reverb_lowpass = fx
            .reverb_lowpass
            .min((11000. * percent("spr_light") * (0.35 + 0.65 * highs.sqrt())).clamp(20., 20000.));
        if *TRACE {
            eprintln!(
                "SO-AUDIO {} at {:?} blocks={occ:.2} dry={:.3} low={:.0} sends={room:.3}/{hall:.3}/{cave:.3}",
                s.identifier, s.position, fx.direct, fx.lowpass
            );
        }
    }
}

#[derive(Clone)]
struct Profiles {
    blocks: Value,
    primitive: Value,
    events: Value,
    sounds: Value,
}
static PF: LazyLock<Profiles> = LazyLock::new(|| Profiles {
    blocks: serde_json::from_str(include_str!("../assets/presencefootsteps/blockmap.json"))
        .unwrap(),
    primitive: serde_json::from_str(include_str!(
        "../assets/presencefootsteps/primitivemap.json"
    ))
    .unwrap(),
    events: serde_json::from_str(include_str!("../assets/presencefootsteps/acoustics.json"))
        .unwrap(),
    sounds: serde_json::from_str(include_str!("../assets/presencefootsteps/sounds.json")).unwrap(),
});

static PACK: std::sync::RwLock<Option<std::sync::Arc<Profiles>>> = std::sync::RwLock::new(None);

// Runs on the resource loader. Dropping a cancelled reload discards the candidate.
pub fn prepare_pack(entries: Vec<(String, Vec<u8>)>) -> impl FnOnce() + Send + 'static {
    let pack = overlay(entries).map(std::sync::Arc::new);
    move || {
        if *TRACE {
            eprintln!("SO-PACK custom={}", pack.is_some())
        }
        *PACK.write().unwrap_or_else(|e| e.into_inner()) = pack;
    }
}
fn overlay(entries: Vec<(String, Vec<u8>)>) -> Option<Profiles> {
    let mut candidate = None;
    for (path, bytes) in entries {
        let Ok(Value::Object(mut data)) = serde_json::from_slice::<Value>(&bytes) else {
            continue;
        };
        let dst = candidate.get_or_insert_with(|| (*PF).clone());
        match path.as_str() {
            "blockmap.json" | "primitivemap.json" => {
                let table = if path == "blockmap.json" {
                    &mut dst.blocks
                } else {
                    &mut dst.primitive
                };
                for (name, value) in data {
                    if value
                        .as_str()
                        .is_some_and(|s| s.len() <= 256 && s.split(',').count() <= 12)
                        && name.len() <= 256
                    {
                        table[name] = value;
                    }
                }
            }
            "acoustics.json" => {
                if let Some(Value::Object(contents)) = data.remove("contents") {
                    for (name, v) in contents {
                        if v.is_object() {
                            dst.events[name] = v;
                        }
                    }
                }
            }
            "sounds.json" => {
                for (key, val) in data {
                    if val["sounds"]
                        .as_array()
                        .is_some_and(|sounds| !sounds.is_empty())
                    {
                        dst.sounds[key] = val;
                    }
                }
            }
            _ => {
                if let Some(name) = path
                    .strip_prefix("acoustics/")
                    .and_then(|s| s.strip_suffix(".json"))
                {
                    if !name.is_empty()
                        && data.keys().any(|s| {
                            matches!(s.as_str(), "walk" | "run" | "jump" | "land" | "wander")
                        })
                    {
                        dst.events[name] = Value::Object(data);
                    }
                }
            }
        }
    }
    candidate
}

impl Scene {
    fn random(&mut self) -> f32 {
        self.rng = self.rng.wrapping_mul(1664525).wrapping_add(1013904223);
        (self.rng >> 8) as f32 / 16777216.
    }
    fn sample(&mut self, v: &Value, default: f32) -> f32 {
        if let Some(x) = v.as_f64() {
            return x as f32;
        }
        if let (Some(a), Some(b)) = (v["min"].as_f64(), v["max"].as_f64()) {
            return a as f32 + (b - a) as f32 * self.random();
        }
        default
    }
    fn emit(&mut self, pf: &Profiles, v: &Value, base: &SoundPlay, delay: u32) {
        if self.queued.len() >= 128 {
            return;
        }
        if let Some(all) = v.as_array() {
            for node in all.iter().take(24) {
                self.emit(pf, node, base, delay)
            }
            return;
        }
        match v["type"].as_str().unwrap_or("") {
            "basic" => {
                let Some(id) = v["name"]
                    .as_str()
                    .map(|s| s.strip_prefix("presencefootsteps:").unwrap_or(s))
                    .filter(|id| id.len() <= 256 && pf.sounds.get(id).is_some())
                else {
                    return;
                };
                let mut s = base.clone();
                s.identifier = format!("presencefootsteps:{id}");
                s.volume *= (self.sample(&v["volume"], 100.) / 100.).clamp(0., 2.);
                if !s.volume.is_finite() {
                    return;
                }
                s.pitch = (self.sample(&v["pitch"], 100.) / 100.).clamp(0.5, 2.);
                if s.pitch.is_finite() {
                    self.queued.push((s, delay));
                }
            }
            "chance" => {
                if self.random() * 100. < self.sample(&v["probability"], 100.) {
                    self.emit(pf, &v["acoustic"], base, delay)
                }
            }
            "delayed" => {
                let wait = self.sample(&v["delay"], 0.);
                self.emit(
                    pf,
                    &v["acoustic"],
                    base,
                    delay.saturating_add((wait / 50.).round() as u32).min(200),
                )
            }
            "probability" => {
                if let Some(items) = v["entries"].as_array() {
                    let weight = |v: &Value| v["weight"].as_f64().unwrap_or(1.) as f32;
                    let mut pick = self.random() * items.iter().map(weight).sum::<f32>();
                    for item in items {
                        pick -= weight(item);
                        if pick < 0. {
                            self.emit(pf, &item["acoustic"], base, delay);
                            break;
                        }
                    }
                }
            }
            _ => {}
        }
    }
    fn profile(&mut self, pf: &Profiles, names: &str, action: &str, base: &SoundPlay) {
        for name in names.split(',').map(str::trim) {
            let events = &pf.events[name];
            let v = events.get(action).or_else(|| match action {
                "run" | "land" => events.get("walk"),
                "jump" => events.get("wander"),
                _ => None,
            });
            if let Some(v) = v {
                self.emit(pf, v, base, 0)
            }
        }
    }
    fn layers(
        &mut self,
        block: &str,
        sound: &str,
        action: &str,
        source: Source,
        pos: [f64; 3],
        key: &str,
        volume: f32,
        wet: bool,
    ) -> bool {
        let active = PACK.read().unwrap_or_else(|e| e.into_inner()).clone();
        let pf = active.as_deref().unwrap_or(&PF);
        let start = self.queued.len();
        let mut base = SoundPlay::at(sound, source, pos)
            .with_volume(volume * percent("pf_volume") * percent(key));
        if action == "run" {
            base.volume *= 1. + percent("pf_speed")
        }
        let above = self.at(DVec3::from(pos) + DVec3::Y * 0.1).0.to_owned();
        let carpet = format!("{above}.carpet");
        let material = pf
            .blocks
            .get(&carpet)
            .or_else(|| pf.blocks.get(block))
            .or_else(|| pf.primitive.get(sound))
            .and_then(Value::as_str)
            .unwrap_or("");
        if material == "NOT_EMITTER" && !wet {
            return false;
        }
        self.profile(pf, material, action, &base);
        if wet || above == "minecraft:water" {
            self.profile(
                pf,
                "mudfine,splash",
                action,
                &base.clone().with_volume(base.volume * percent("pf_wet")),
            );
        }
        let foliage = format!("{above}.foliage");
        if let Some(names) = pf.blocks[&foliage].as_str() {
            self.profile(
                pf,
                names,
                action,
                &base
                    .clone()
                    .with_volume(base.volume * percent("pf_foliage")),
            );
        }
        if self.queued.len() > start
            && key == "pf_self"
            && enabled("pf_boots")
            && !self.boots.is_empty()
        {
            self.profile(pf, self.boots, action, &base);
        }
        if *TRACE {
            eprintln!(
                "SO-STEP {action} {key} {block} {material} layers={}",
                self.queued.len() - start
            );
        }
        self.queued.len() > start
    }
    fn replace_step(&mut self, s: &mut SoundPlay) -> bool {
        if !enabled("presence_footsteps") || s.relative {
            return true;
        }
        let id = s.identifier.as_str();
        if enabled("pf_gallop") && id.ends_with("entity.horse.gallop") {
            return false;
        }
        if !(id.ends_with(".step") || id.ends_with(".step_wood")) {
            return true;
        }
        let point = DVec3::from(s.position);
        let own = s.source == Source::Players && point.distance_squared(self.feet) < 1.0;
        let key = match s.source {
            Source::Players if own => "pf_self",
            Source::Players if enabled("pf_multi") => "pf_players",
            Source::Hostile if number("pf_entities") < 2 => "pf_hostile",
            Source::Neutral if number("pf_entities") == 0 => "pf_passive",
            _ => return true,
        };
        let floor = self.at(point - DVec3::Y * 0.15).0.to_owned();
        let action = if own && self.sprint { "run" } else { "walk" };
        let first = self.queued.len();
        if !self.layers(
            &floor, id, action, s.source, s.position, key, s.volume, false,
        ) {
            return true;
        }
        // Replace the live channel once. Later layers are submitted by the client tick.
        let Some(i) = self.queued[first..]
            .iter()
            .position(|(_, after)| *after == 0)
        else {
            return false;
        };
        let (layer, _) = self.queued.remove(first + i);
        s.identifier = layer.identifier;
        s.pitch = layer.pitch;
        s.volume = layer.volume;
        s.volume > 0.
    }
}

fn voice_send(w: &mut Scene) -> Option<SoundPlay> {
    if !w.initialized {
        return None;
    }
    let [room, hall, cavern] = w.environment();
    let mut clip = SoundPlay::ui("sodium_options:voice_reflections");
    clip.source = Source::Voice;
    let gain = percent("spr_gain") * 0.55;
    let fx = &mut clip.effects;
    fx.direct = 0.;
    fx.room = (room * gain).min(0.8);
    fx.hall = (hall * gain).min(0.8);
    fx.cavern = (cavern * gain).min(0.8);
    fx.reverb_lowpass = (11000. * percent("spr_light")).clamp(20., 20000.);
    (fx.room + fx.hall + fx.cavern > 0.).then_some(clip)
}
fn voice_tick(host: &dyn ClientHost) {
    let route = if enabled("voice_chat") && enabled("sound_physics") && enabled("spr_voice") {
        voicechat_engine::room_route()
    } else {
        None
    };
    // Never route private audio to a second device. Both defaults use the OS sink.
    let (active, monitor) = route.map_or((false, false), |(device, unmuted)| {
        (
            device == host.audio_device(),
            unmuted && enabled("spr_self"),
        )
    });
    let [remote, own] = voicechat_engine::mix::take_sends(active, monitor);
    if remote.is_empty() && own.is_empty() {
        return;
    }
    let clip = { voice_send(&mut scene()) };
    if let Some(clip) = clip {
        for (samples, volume) in [(&remote, 1.), (&own, 0.35)] {
            if !samples.is_empty() {
                let _ =
                    host.play_local_pcm(&clip.clone().with_volume(volume), samples, 48000, 1, 0, 0);
            }
        }
    }
}

pub fn tick(host: &dyn ClientHost) {
    voice_tick(host);
    if !enabled("presence_footsteps") {
        scene().queued.clear();
        return;
    }
    let boots = if enabled("pf_boots") {
        host.local_equipment(mod_api::EquipmentSlot::Feet)
            .map(|s| s.item().id(host).to_string())
    } else {
        None
    };
    let queue = {
        let mut w = scene();
        w.boots = match boots.as_deref() {
            Some("minecraft:leather_boots") => "boots",
            Some("minecraft:diamond_boots" | "minecraft:netherite_boots") => "heavyboots",
            Some(
                "minecraft:chainmail_boots"
                | "minecraft:golden_boots"
                | "minecraft:iron_boots"
                | "minecraft:copper_boots",
            ) => "metalboots",
            _ => "",
        };
        std::mem::take(&mut w.queued)
    };
    for (s, delay) in queue {
        if s.volume > 0. {
            let _ = host.play_local_sound(&s, delay);
        }
    }
}
pub fn step(host: &dyn ClientHost, e: &mut mod_api::EntityFootstepEvent<'_>) -> mod_api::Flow {
    use mod_api::Flow;
    if !enabled("presence_footsteps") || e.swimming {
        return Flow::Continue;
    }
    let queue = {
        let mut w = scene();
        if !w.initialized || w.flying {
            return Flow::Continue;
        }
        let Some((floor, _)) = w.states.get(e.state.0 as usize).cloned() else {
            return Flow::Continue;
        };
        let action = if w.sprint { "run" } else { "walk" };
        let pos = w.feet.to_array();
        let start = w.queued.len();
        if !w.layers(
            &floor,
            e.sound,
            action,
            Source::Players,
            pos,
            "pf_self",
            e.volume,
            e.muffled,
        ) {
            return Flow::Continue;
        }
        w.queued.split_off(start)
    };
    let mut accepted = false;
    for (s, after) in queue {
        if s.volume == 0. || host.play_local_sound(&s, after).is_some() {
            accepted = true;
        }
    }
    if accepted {
        Flow::Cancel
    } else {
        Flow::Continue
    }
}
pub fn play(e: &mut mod_api::PlaySoundEvent<'_>) {
    if !enabled("presence_footsteps") && !enabled("sound_physics") {
        return;
    }
    let Some(s) = e.sound.as_mut() else { return };
    if matches!(s.source, Source::Voice | Source::Ui | Source::Music) || s.relative {
        return;
    }
    let mut w = scene();
    if !w.initialized {
        return;
    }
    if e.starting && !w.replace_step(s) {
        *e.sound = None;
        return;
    }
    w.filter(s);
}
pub fn started(s: &SoundPlay) {
    if *TRACE {
        eprintln!(
            "SO-PLAY {} {:?} gain={:.3} lp={:.0} sends={:.3}/{:.3}/{:.3}",
            s.identifier,
            s.source,
            s.volume,
            s.effects.lowpass,
            s.effects.room,
            s.effects.hall,
            s.effects.cavern
        );
    }
}

pub fn proximity(at: [f64; 3]) -> Option<(f32, f32)> {
    if !enabled("sound_physics") || !enabled("spr_voice") {
        return None;
    }
    // Avoid waiting for the game thread from the decoder.
    let world = WORLD.try_lock().ok()?;
    if !world.initialized {
        return None;
    }
    world.voice_path(DVec3::from(at))
}

pub fn draw_debug(event: &mut mod_api::SubmitCustomGeometryEvent<'_>) {
    if !enabled("sound_physics") {
        return;
    }
    let bounce = enabled("spr_bounces_view");
    let obstruction = enabled("spr_occlusion_view");
    if !bounce && !obstruction {
        return;
    }
    let lines = {
        let w = scene();
        let mut lines = Vec::new();
        if bounce && w.bounce_time.is_some_and(|t| t.elapsed().as_secs() < 2) {
            lines.extend_from_slice(&w.bounce_lines);
        }
        if obstruction && w.direct_time.is_some_and(|t| t.elapsed().as_secs() < 2) {
            lines.extend_from_slice(&w.direct_lines);
        }
        lines
    };
    for batch in lines.chunks(128) {
        let _ = event.draw.lines(batch);
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn native_reverb_send_has_no_dry_signal() {
        let mut w = fixture(|p| if p.iter().any(|n| n.abs() >= 4) { 1 } else { 0 });
        let s = voice_send(&mut w).unwrap();
        assert_eq!(s.source, Source::Voice);
        assert_eq!(s.effects.direct, 0.);
        assert!(s.effects.room > 0. && s.effects.hall > 0.);
        let mut open = fixture(|_| 0);
        assert!(voice_send(&mut open).is_none());
    }
    #[test]
    fn proximity_bus_excludes_nonpositional_and_clears() {
        use voicechat_engine::mix::{Frame, Mixer, take_sends};
        let mut m = Mixer::default();
        let feed = |m: &mut Mixer, spatial| {
            m.push(
                1,
                Frame {
                    pcm: vec![0.3; 960],
                    gain: [0.4, 0.6],
                    positional: spatial,
                },
            );
            m.end(1);
            for _ in 0..962 {
                let _ = m.sample(48000);
            }
            m.clear();
        };
        take_sends(true, false);
        feed(&mut m, false);
        assert!(take_sends(true, false)[0].is_empty());
        feed(&mut m, true);
        let [remote, own] = take_sends(true, false);
        assert!(remote.iter().any(|s| *s != 0) && own.is_empty());
        feed(&mut m, true);
        assert!(take_sends(false, false)[0].is_empty());
    }
    #[test]
    fn pack_can_remap_a_surface_and_add_an_event() {
        let custom = overlay(vec![
            (
                "blockmap.json".into(),
                br#"{"minecraft:stone":"fixture"}"#.to_vec(),
            ),
            (
                "acoustics/fixture.json".into(),
                br#"{"type":"events","walk":{"type":"basic","name":"fixture.shoe"}}"#.to_vec(),
            ),
            (
                "sounds.json".into(),
                br#"{"fixture.shoe":{"sounds":["presencefootsteps:fixture/shoe"]}}"#.to_vec(),
            ),
        ])
        .unwrap();
        assert_eq!(custom.blocks["minecraft:stone"], "fixture");
        assert_eq!(custom.blocks["minecraft:grass_block"], "grass");
        let mut w = fixture(|_| 1);
        w.profile(&custom, "fixture", "walk", &bell());
        assert_eq!(w.queued[0].0.identifier, "presencefootsteps:fixture.shoe");
        assert_eq!(PF.blocks["minecraft:stone"], "stone");
        assert!(overlay(vec![("blockmap.json".into(), b"invalid".to_vec())]).is_none());
    }

    #[test]
    fn incoming_voice_filter_uses_obstruction_and_resets() {
        let mut filter = voicechat_engine::mix::DirectFilter::default();
        let clear = fixture(|_| 0);
        let wall = fixture(|p| if p[0] == 2 { 1 } else { 0 });
        let at = DVec3::new(5.5, 1.5, 0.5);
        assert!(clear.voice_path(at).is_none());
        assert!(wall.voice_path(DVec3::splat(f64::NAN)).is_none());
        let path = wall.voice_path(at).unwrap();
        let mut samples = [1., -1., 1., -1.];
        filter.apply(&mut samples, Some(path));
        assert!(samples.iter().all(|v| v.is_finite() && v.abs() < 0.65));
        let mut next = [0.];
        filter.apply(&mut next, Some(path));
        assert_ne!(next[0], 0.);
        filter.apply(&mut next, None);
        next[0] = 0.;
        filter.apply(&mut next, Some(path));
        assert_eq!(next[0], 0.);
    }

    use super::*;
    fn fixture(get: impl Fn([i32; 3]) -> u32 + Send + Sync + 'static) -> Scene {
        Scene {
            initialized:true,
            lookup: Some(Box::new(get)),
            states: [
                "air",
                "stone",
                "wool",
                "oak_planks",
                "grass_block",
                "water",
                "sand",
                "short_grass",
            ]
            .iter()
            .map(|name| (format!("minecraft:{name}"), material(name, name, true)))
            .collect(),
            eye: DVec3::new(0.5, 1.5, 0.5),
            ..Scene::default()
        }
    }
    fn bell() -> SoundPlay {
        SoundPlay::at("minecraft:block.bell.use", Source::Blocks, [5.5, 1.5, 0.5])
    }
    #[test]
    fn wall_and_room_paths() {
        let mut open = fixture(|_| 0);
        let mut dry = bell();
        open.filter(&mut dry);
        assert_eq!(dry.effects.direct, 1.);
        assert_eq!(open.environment(), [0.; 3]);
        let mut wall = fixture(|p| if p[0] == 2 { 1 } else { 0 });
        let mut wet = bell();
        wall.filter(&mut wet);
        assert!(
            wet.effects.lowpass < dry.effects.lowpass && wet.effects.direct < dry.effects.direct
        );
        let closed = |size: i32, block| {
            fixture(move |p| {
                if p.iter().any(|n| n.abs() >= size) {
                    block
                } else {
                    0
                }
            })
        };
        let stone = closed(4, 1).environment();
        let wool = closed(4, 2).environment();
        assert!(stone[0] > wool[0] && stone[1] > 0.);
        assert!(closed(15, 1).environment()[2] > stone[2]);
        let mut under = bell();
        fixture(|_| 5).filter(&mut under);
        assert!(under.effects.lowpass < dry.effects.lowpass);
    }
    #[test]
    fn no_voice_ui_music_or_relative_filtering() {
        let mut w = fixture(|_| 1);
        for source in [Source::Voice, Source::Ui, Source::Music] {
            let mut s = bell();
            s.source = source;
            let before = s.effects;
            w.filter(&mut s);
            assert_eq!(s.effects, before)
        }
        let mut s = bell();
        s.relative = true;
        let before = s.effects;
        w.filter(&mut s);
        assert_eq!(s.effects, before);
    }
    #[test]
    fn material_lookup_and_layers() {
        let mut w = fixture(|p| if p[1] == 0 { 4 } else { 7 });
        w.boots = "metalboots";
        assert!(w.layers(
            "minecraft:grass_block",
            "",
            "run",
            Source::Players,
            [0., 1., 0.],
            "pf_self",
            0.15,
            true
        ));
        assert!(w.queued.len() >= 3);
        assert!(
            w.queued
                .iter()
                .any(|(s, _)| s.identifier.contains("grass_run"))
        );
        for floor in ["stone", "oak_planks", "sand", "grass_block"] {
            w.queued.clear();
            let id = format!("minecraft:{floor}");
            assert!(w.layers(
                &id,
                "",
                "walk",
                Source::Players,
                [0., 1., 0.],
                "pf_self",
                0.15,
                false
            ));
            assert!(w.queued[0].0.identifier.starts_with("presencefootsteps:"));
        }
    }
    #[test]
    fn entity_sound_replaces_one_and_ignores_unrelated_events() {
        let mut w = fixture(|_| 1);
        for source in [Source::Hostile, Source::Players, Source::Neutral] {
            let mut step = SoundPlay::at("minecraft:entity.zombie.step", source, [2.5, 1., 1.5]);
            assert!(w.replace_step(&mut step));
            assert!(step.identifier.contains("pf_presence.stone"));
            assert!(w.queued.is_empty());
        }
        let mut s = bell();
        assert!(w.replace_step(&mut s));
        assert_eq!(s.identifier, bell().identifier);
    }
}
