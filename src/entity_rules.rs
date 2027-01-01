// Extended EMF/ETF filters run only at Horizon's normal mob texture checks.
// A private marker in the selector's copy of Seen carries the result alongside
// the existing block tests. Markers never enter the registry, level or save.
use super::Game;
use chrono::{Datelike, Timelike};
use horizon_client::mobs::{self, Mob, Species, random_textures::Seen};
use horizon_core::nbt::Tag;
use horizon_optifine::{BlockMatch, Name, Properties, RangeList};
use std::cell::OnceCell;
use std::{
    cell::RefCell,
    collections::{BTreeMap, BTreeSet, HashMap},
    sync::{
        RwLock,
        atomic::{AtomicBool, Ordering},
    },
};

#[derive(Default)]
pub(super) struct Rules {
    groups: Vec<Group>,
    known: BTreeMap<(bool, Vec<(String, String)>), usize>,
}

struct Group {
    tests: Vec<Test>,
    // With a pre-existing blocks.N use a veto, preserving the native OR list.
    veto: bool,
    marker: String,
}

const WORDS: usize = 4;
static ACTIVE: AtomicBool = AtomicBool::new(false);

// The integrated server omits metadata field 4. Observe only the flag requested
// by a pack, without changing packets, saves, sounds or live entity fields.
static NEED_SILENT: AtomicBool = AtomicBool::new(false);
static SILENT: RwLock<BTreeMap<u32, LocalFlag>> = RwLock::new(BTreeMap::new());
struct LocalFlag {
    world: String,
    dim: String,
    kind: String,
    tick: i64,
}

pub(super) fn observe_local(g: &Game<'_>, m: &Mob) {
    if !NEED_SILENT.load(Ordering::Acquire) {
        return;
    }
    if !m.silent
        && !SILENT
            .read()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .contains_key(&m.id)
    {
        return;
    }
    let mut cache = SILENT
        .write()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    if !m.silent {
        cache.remove(&m.id);
        return;
    }
    let tick = g.world.game_time;
    if cache.len() >= 4096 {
        cache.retain(|_, v| v.tick.abs_diff(tick) < 100);
        if cache.len() >= 4096 && !cache.contains_key(&m.id) {
            return;
        }
    }
    if let Some(old) = cache.get_mut(&m.id)
        && old.world == g.level.name
        && old.dim == g.dim.id()
        && old.kind == m.kind.id
    {
        old.tick = tick;
    } else {
        cache.insert(
            m.id,
            LocalFlag {
                world: g.level.name.clone(),
                dim: g.dim.id().to_owned(),
                kind: m.kind.id.clone(),
                tick,
            },
        );
    }
}

fn silent(g: &Game<'_>, m: &Mob) -> bool {
    if m.silent {
        return true;
    }
    let Some(server) = g.integrated.as_ref() else {
        return false;
    };
    let cache = SILENT
        .read()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    cache.get(&m.id).is_some_and(|v| {
        v.world == server.world_name
            && v.dim == g.dim.id()
            && v.kind == m.kind.id
            && g.world.game_time.abs_diff(v.tick) < 100
    })
}

fn silent_rule(v: &str) -> Option<Test> {
    let (value, negate) = horizon_optifine::cit::ValueTest::parse(v)?;
    let pred = horizon_optifine::random::NbtTest {
        path: vec!["Silent".into()],
        value,
        negate,
    };
    let yes = Tag::compound([("Silent", Tag::Byte(1))]);
    let no = Tag::Compound(Default::default());
    let hit = |tag: &Tag| horizon_client::cit::entity_nbt_test(&pred, tag) != negate;
    Some(Test::Silent([hit(&no), hit(&yes)]))
}

static LIVE: RwLock<(u64, Vec<Group>)> = RwLock::new((0, Vec::new()));

pub(super) fn active() -> bool {
    ACTIVE.load(Ordering::Acquire)
}

impl Rules {
    pub(super) fn install(self) {
        let mut live = LIVE
            .write()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        live.0 = live.0.wrapping_add(1);
        live.1 = self.groups;
        NEED_SILENT.store(
            live.1.iter().any(|group| {
                group
                    .tests
                    .iter()
                    .any(|test| matches!(test, Test::Silent(_)))
            }),
            Ordering::Release,
        );
        SILENT
            .write()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clear();
        ACTIVE.store(!live.1.is_empty(), Ordering::Release);
    }

    pub(super) fn translate(&mut self, props: &mut Properties) -> bool {
        let mut groups = BTreeMap::<u32, Vec<((String, String), Test)>>::new();
        for (key, value) in &props.entries {
            let Some((kind, n)) = key.split_once('.') else {
                continue;
            };
            let (n, field) = n.split_once('.').map_or((n, None), |(n, s)| (n, Some(s)));
            let mut extended = String::new();
            let kind = if let Some(f) = field {
                if !(matches!(kind, "nbtVehicle" | "nbtClient") || (kind == "nbt" && f == "Silent"))
                {
                    continue;
                }
                extended.push_str(kind);
                extended.push('.');
                extended.push_str(f);
                &extended
            } else {
                kind
            };
            let Ok(num) = n.parse::<u32>() else { continue };
            if value.trim().is_empty() || n.starts_with('0') {
                continue;
            }
            if let Some(test) = parse(kind, value) {
                groups
                    .entry(num)
                    .or_default()
                    .push(((kind.into(), value.clone()), test));
            }
        }
        if groups.is_empty() {
            return false;
        }
        let mut consumed = BTreeSet::new();
        for (num, mut group) in groups {
            let key = format!("blocks.{num}");
            let blocks = props.entries.iter().position(|(k, _)| k == &key);
            if blocks.is_some_and(|i| props.entries[i].1.trim().is_empty()) {
                continue;
            }
            group.sort_by(|a, b| a.0.cmp(&b.0));
            let (keys, tests): (Vec<_>, Vec<_>) = group.into_iter().unzip();
            let veto = blocks.is_some();
            let sig = (veto, keys);
            let i = if let Some(i) = self.known.get(&sig) {
                *i
            } else {
                let i = self.groups.len();
                // shortcut: bound the per-mob cache to 256 distinct condition groups per reload.
                if i >= WORDS * 64 {
                    continue;
                }
                self.groups.push(Group {
                    tests,
                    veto,
                    marker: format!("sodium_options:filter_{i}"),
                });
                self.known.insert(sig.clone(), i);
                i
            };
            let marker = &self.groups[i].marker;
            if let Some(index) = blocks {
                props.entries[index].1.push_str(" !");
                props.entries[index].1.push_str(marker);
            } else {
                props.entries.push((key, marker.clone()));
            }
            for (kind, _) in sig.1 {
                consumed.insert(if let Some((prefix, field)) = kind.split_once('.') {
                    format!("{prefix}.{num}.{field}")
                } else {
                    format!("{kind}.{num}")
                });
            }
        }
        props.entries.retain(|(k, _)| !consumed.contains(k));
        !consumed.is_empty()
    }
}

struct Snapshot {
    seed: i32,
    original: Seen,
    mask: [u64; WORDS],
}

thread_local! {
    static CACHE: RefCell<(u64,HashMap<u32,Snapshot>)> = RefCell::default();
}

pub(super) fn refresh(
    game: &Game<'_>,
    mob: &Mob,
    seed: i32,
    locate: impl FnOnce() -> Seen,
) -> Option<Seen> {
    let live = LIVE
        .read()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    if live.1.is_empty() {
        return None;
    }
    CACHE.with_borrow_mut(|(generation, cache)| {
        let changed = *generation != live.0;
        if changed {
            *generation = live.0;
            cache.clear();
        }
        if cache.len() > game.mobs.len().saturating_mul(2).max(512) {
            let ids: BTreeSet<_> = game.mobs.iter().map(|m| m.id).collect();
            cache.retain(|id, _| ids.contains(id));
        }
        let new =
            !mob.random_textures.has_seen() || cache.get(&mob.id).is_none_or(|s| s.seed != seed);
        if new {
            cache.insert(
                mob.id,
                Snapshot {
                    seed,
                    original: locate(),
                    mask: [0; WORDS],
                },
            );
        }
        let snap = cache.get_mut(&mob.id)?;
        let facts = Readings::default();
        let mut mask = [0u64; WORDS];
        for (i, group) in live.1.iter().enumerate() {
            if group.tests.iter().all(|t| t.matches(game, mob, &facts)) != group.veto {
                mask[i / 64] |= 1 << (i % 64);
            }
        }
        if !new && mask == snap.mask {
            return None;
        }
        snap.mask = mask;
        let mut seen = snap.original.clone();
        for (i, group) in live.1.iter().enumerate() {
            if mask[i / 64] & (1 << (i % 64)) != 0 {
                seen.blocks.push((group.marker.clone(), Vec::new()));
            }
        }
        Some(seen)
    })
}

type Numeric = fn(&Game<'_>, &Mob) -> Option<f64>;
type Boolean = fn(&Game<'_>, &Mob) -> bool;

enum Test {
    Silent([bool; 2]),
    Related(bool, horizon_optifine::random::NbtTest),
    Calendar(fn(&chrono::DateTime<chrono::Local>) -> u32, RangeList),
    Constant(bool),
    Bool(Boolean, bool),
    Int(Numeric, RangeList),
    Decimal(Numeric, Vec<(f64, f64)>),
    Names(Field, Vec<(Name, bool)>),
    Slots(usize, usize, bool),
    Blocks(i32, bool, Vec<(BlockMatch, bool)>),
}

enum Field {
    Entity,
    Team,
    Dimension,
    Items,
    Language,
    Pack,
    Weather,
    BiomeTag,
    Mod,
}

fn bool_test(f: Boolean, s: &str) -> Option<Test> {
    Some(Test::Bool(
        f,
        match s.to_ascii_lowercase().as_str() {
            "true" | "1" => true,
            "false" | "0" => false,
            _ => return None,
        },
    ))
}

fn int(f: Numeric, s: &str) -> Option<Test> {
    Some(Test::Int(f, RangeList::parse(s)?))
}

fn decimal(f: Numeric, s: &str) -> Option<Test> {
    let scalar = |s: &str| {
        s.trim_matches(['(', ')'])
            .parse::<f32>()
            .ok()
            .filter(|v| v.is_finite())
            .map(f64::from)
    };
    let spans = s
        .split_whitespace()
        .map(|word| {
            if let Some(v) = scalar(word) {
                return Some((v, v));
            }
            word.match_indices('-').find_map(|(i, _)| {
                let (a, b) = (scalar(&word[..i])?, scalar(&word[i + 1..])?);
                Some((a.min(b), a.max(b)))
            })
        })
        .collect::<Option<Vec<_>>>()?;
    (!spans.is_empty()).then_some(Test::Decimal(f, spans))
}

fn names(field: Field, value: &str) -> Option<Test> {
    let v = value.trim_start_matches('!');
    let words = if ["regex:", "iregex:", "pattern:", "ipattern:"]
        .iter()
        .any(|p| v.starts_with(p))
    {
        vec![value]
    } else {
        value.split_whitespace().collect()
    };
    let list = words
        .into_iter()
        .map(|w| {
            let key = w.strip_prefix('!').unwrap_or(w);
            let key = if matches!(field, Field::BiomeTag) {
                let key = key.trim_start_matches('#');
                horizon_optifine::matchers::namespaced(key)
            } else {
                key.to_owned()
            };
            if key.is_empty() {
                return None;
            }
            Some((Name::parse(&key)?, w.starts_with('!')))
        })
        .collect::<Option<Vec<_>>>()?;
    Some(Test::Names(field, list))
}

// ETF 26.x matches the type path. Older packs also use variant for
// coat/biome NBT values such as "ashen" or "warm". Keep those native.
pub(super) fn matches_type(value: &str) -> bool {
    let Some(Test::Names(_, list)) = names(Field::Entity, value) else {
        return false;
    };
    list.iter().any(|(name, _)|
        mobs::species::ALL.iter().any(|d| name.matches(d.name))
        || matches!(name, Name::Exact(s) if s.strip_prefix("minecraft:").is_some_and(|path| mobs::species::ALL.iter().any(|d| d.name == path))))
}

fn coords(m: &Mob) -> [i32; 3] {
    [m.position.x, m.position.y, m.position.z].map(|v| v.floor() as i32)
}

// Only build these views when a loaded rule actually asks for them. The save
// command's player_nbt() would synchronize the world and mutate the level.
#[derive(Default)]
struct Readings {
    now: OnceCell<chrono::DateTime<chrono::Local>>,
    vehicle: OnceCell<Option<Tag>>,
    player: OnceCell<Option<Tag>>,
}
fn player_data(g: &Game<'_>) -> Option<Tag> {
    let p = g.player.as_ref()?;
    let mut tag = Tag::compound([
        ("Health", Tag::Float(p.health.health().to_bits())),
        (
            "AbsorptionAmount",
            Tag::Float(p.health.absorption().to_bits()),
        ),
        ("foodLevel", Tag::Int(p.health.food.food as i32)),
        (
            "foodSaturationLevel",
            Tag::Float(p.health.food.saturation.to_bits()),
        ),
        ("SelectedItemSlot", Tag::Int(g.selected as i32)),
        ("playerGameType", Tag::Int(g.mode_id())),
        ("Dimension", Tag::String(g.dim.id().into())),
    ]);
    if let Some(s) = g.stack_in(g.selected)
        && let Tag::Compound(values) = &mut tag
    {
        values.insert(
            "SelectedItem".into(),
            Tag::compound([
                ("id", Tag::String(s.item.as_ref().into())),
                ("count", Tag::Int(s.count as i32)),
            ]),
        );
    }
    Some(tag)
}

fn vehicle_data(g: &Game<'_>, m: &Mob) -> Option<Tag> {
    let id = m.extra.mount?;
    let index = g
        .mob_index
        .cached(&g.mobs, id)
        .or_else(|| g.mobs.iter().position(|v| v.id == id))?;
    let uuid = |id| g.persist.uuids.get(&id).copied();
    Some(horizon_client::entity_nbt::mob_to_nbt(
        &g.mobs[index],
        uuid(id).unwrap_or_default(),
        None,
        None,
        uuid,
    ))
}

fn related(key: &str, v: &str) -> Option<Test> {
    let (owner, path) = key.split_once('.')?;
    let client = owner == "nbtClient";
    if client
        && !matches!(
            path,
            "Health"
                | "AbsorptionAmount"
                | "foodLevel"
                | "foodSaturationLevel"
                | "SelectedItemSlot"
                | "playerGameType"
                | "Dimension"
                | "SelectedItem"
                | "SelectedItem.id"
                | "SelectedItem.count"
        )
    {
        return None;
    }
    if !client && owner != "nbtVehicle" || path.len() > 256 || path.split('.').any(str::is_empty) {
        return None;
    }
    let (value, negate) = horizon_optifine::cit::ValueTest::parse(v)?;
    let path = path
        .split('.')
        .map(|p| {
            p.strip_prefix('~')
                .map_or_else(|| p.to_owned(), |key| format!("minecraft:{key}"))
        })
        .collect();
    Some(Test::Related(
        client,
        horizon_optifine::random::NbtTest {
            path,
            value,
            negate,
        },
    ))
}

fn installed_version(s: &str) -> Option<Test> {
    fn version(s: &str) -> Option<[u32; 3]> {
        let mut v = [0; 3];
        for (i, n) in s.split('.').enumerate() {
            *v.get_mut(i)? = n.parse().ok()?;
        }
        Some(v)
    }
    let actual = version(horizon_core::VANILLA_VERSION)?;
    let mut hit = false;
    for span in s.split_whitespace() {
        let (a, b) = span.split_once('-').unwrap_or((span, span));
        let (a, b) = (version(a)?, version(b)?);
        hit |= a.min(b) <= actual && actual <= a.max(b);
    }
    Some(Test::Constant(hit))
}

fn calendar(f: fn(&chrono::DateTime<chrono::Local>) -> u32, v: &str) -> Option<Test> {
    Some(Test::Calendar(f, RangeList::parse(v)?))
}

fn parse(k: &str, v: &str) -> Option<Test> {
    match k {
        "nbt.Silent" => silent_rule(v),
        "sodium_options:in_rain" => bool_test(
            |g, m| {
                let [x, y, z] = coords(m);
                let top = (m.position.y + f64::from(m.height())).floor() as i32;
                g.raining_at(super::BlockPos::new(x, y, z))
                    || (y != top && g.raining_at(super::BlockPos::new(x, top, z)))
            },
            v,
        ),
        "variant" | "variants" => names(Field::Entity, v),
        "isClientPlayer" | "clientPlayer" => bool_test(
            |g, m| {
                m.kind.id == "minecraft:player"
                    && g.level
                        .player_uuid
                        .as_ref()
                        .is_some_and(|id| g.persist.uuids.get(&m.id) == Some(id))
            },
            v,
        ),
        // ETF's preview UUID uses 12345 in both low words. Real entities,
        // including mobs spawned by a spawner, are not preview instances.
        "isSpawner" | "spawner" => bool_test(
            |g, m| {
                g.persist
                    .uuids
                    .get(&m.id)
                    .is_some_and(|id| id[2..] == [12345, 12345])
            },
            v,
        ),
        k if k.starts_with("nbtClient.") || k.starts_with("nbtVehicle.") => related(k, v),
        "minecraftVersion" => installed_version(v),
        "modLoaded" | "modsLoaded" => names(Field::Mod, v),
        // java.util.Calendar uses January=0 and Sunday=1.
        "month" => calendar(|t| t.month0(), v),
        "monthDay" | "dayMonth" => calendar(|t| t.day(), v),
        "yearDay" | "dayYear" => calendar(|t| t.ordinal(), v),
        "weekDay" | "dayWeek" => calendar(|t| t.weekday().number_from_sunday(), v),
        "year" => calendar(|t| t.year() as u32, v),
        "hour" => calendar(|t| t.hour(), v),
        "minute" => calendar(|t| t.minute(), v),
        "second" => calendar(|t| t.second(), v),
        "regionalDifficulty" | "regional_difficulty" => {
            decimal(|g, _| Some(g.difficulty_id().into()), v)
        }
        "moving" | "is_moving" => bool_test(|_, m| m.velocity.x != 0.0 || m.velocity.z != 0.0, v),
        "angry" | "isAngry" | "is_angry" | "aggressive" | "is_aggressive" => bool_test(
            |_, m| m.is_aggressive() || m.extra.anger > 0 || m.extra.angry_at.is_some(),
            v,
        ),
        "screamingGoat" | "screaming_goat" => bool_test(|_, m| m.extra.screaming, v),
        "hardcore" => bool_test(|g, _| g.level.hardcore, v),
        "usingShaders" => bool_test(|g, _| g.shader_pack_active(), v),
        "teammate" | "isTeammate" => bool_test(
            |g, m| {
                g.mob_team_of(m)
                    .zip(g.player_team())
                    .is_some_and(|(x, y)| x.name == y.name)
            },
            v,
        ),
        "clientGameMode" => int(|g, _| Some(g.mode_id().into()), v),
        "difficulty" => int(|g, _| Some(g.difficulty_id().into()), v),
        "llamaInventory" => int(
            |_, m| {
                matches!(m.species(), Species::Llama | Species::TraderLlama)
                    .then(|| mobs::llama::inventory_columns(m).into())
            },
            v,
        ),
        "light" => int(
            |g, m| {
                let [x, y, z] = coords(m);
                let light = g.world.light(x, y, z);
                Some(
                    (light & 15)
                        .max((light >> 4).saturating_sub(g.sky_darken().clamp(0, 15) as u8))
                        .into(),
                )
            },
            v,
        ),
        "distance" | "distanceFromPlayer" => decimal(
            |g, m| {
                let p = g.player.as_ref()?.position;
                let d = m.position;
                Some(((d.x - p.x).powi(2) + (d.y - p.y).powi(2) + (d.z - p.z).powi(2)).sqrt())
            },
            v,
        ),
        "maxHealth" | "max_health" => decimal(|_, m| Some(mobs::finalize::max_health(m).into()), v),
        "speed" | "maxSpeed" | "speeds" => decimal(|_, m| Some(m.movement_speed()), v),
        "jump" | "jumpHeight" | "jumpStrength" => decimal(
            |_, m| {
                matches!(
                    m.species(),
                    Species::Horse
                        | Species::Donkey
                        | Species::Mule
                        | Species::SkeletonHorse
                        | Species::ZombieHorse
                        | Species::Llama
                        | Species::TraderLlama
                )
                .then_some(m.attrs.jump_strength)
            },
            v,
        ),
        "temperature" => decimal(
            |g, m| {
                g.level_temperature_at(g.native_level_here()?, coords(m))
                    .map(f64::from)
            },
            v,
        ),
        "moonPhase" => int(
            |g, _| Some(g.world.day_time.div_euclid(24_000).rem_euclid(8) as f64),
            v,
        ),
        "dayTime" => int(|g, _| Some(g.world.day_time.rem_euclid(24_000) as f64), v),
        "weather" => names(Field::Weather, v),
        "dimension" => names(Field::Dimension, v),
        "language" => names(Field::Language, v),
        "team" | "teams" => names(Field::Team, v),
        "biomeTag" | "biomeTags" => names(Field::BiomeTag, v),
        "resourcepack" | "resourcepackLoaded" => names(Field::Pack, v),
        "items" | "item" => match v {
            "any" => Some(Test::Slots(0, 8, true)),
            "none" => Some(Test::Slots(0, 8, false)),
            "holding" => Some(Test::Slots(0, 2, true)),
            "wearing" => Some(Test::Slots(2, 7, true)),
            _ => names(Field::Items, v),
        },
        "blockBelow" | "blockBelowSolid" | "blockAbove" | "blockAboveSolid" => {
            let blocks = v
                .split_whitespace()
                .map(|w| {
                    Some((
                        BlockMatch::parse(w.strip_prefix('!').unwrap_or(w))?,
                        w.starts_with('!'),
                    ))
                })
                .collect::<Option<Vec<_>>>()?;
            Some(Test::Blocks(
                if k.starts_with("blockAbove") { 1 } else { -1 },
                k.ends_with("Solid"),
                blocks,
            ))
        }
        _ => None,
    }
}

fn included<T>(list: &[(T, bool)], test: impl Fn(&T) -> bool) -> bool {
    let mut positive = false;
    let mut hit = false;
    for (t, no) in list {
        if *no {
            if test(t) {
                return false;
            }
        } else {
            positive = true;
            hit |= test(t);
        }
    }
    hit || !positive
}

impl Test {
    fn matches(&self, g: &Game<'_>, m: &Mob, facts: &Readings) -> bool {
        match self {
            Self::Related(client, test) => {
                let data = if *client {
                    facts.player.get_or_init(|| player_data(g))
                } else {
                    facts.vehicle.get_or_init(|| vehicle_data(g, m))
                };
                data.as_ref().is_some_and(|tag| {
                    horizon_client::cit::entity_nbt_test(test, tag) != test.negate
                })
            }
            Self::Constant(v) => *v,
            Self::Calendar(field, r) => {
                r.contains(field(facts.now.get_or_init(chrono::Local::now)) as i32)
            }
            Self::Silent(values) => values[usize::from(silent(g, m))],
            Self::Bool(f, b) => f(g, m) == *b,
            Self::Int(f, r) => f(g, m).is_some_and(|x| r.contains(x as i32)),
            Self::Decimal(f, r) => f(g, m).is_some_and(|x| {
                let x = f64::from(x as f32);
                r.iter().any(|&(lo, hi)| lo <= x && x <= hi)
            }),
            Self::Slots(start, end, expected) => {
                (*start..*end).any(|i| m.extra.equipment[i].is_some()) == *expected
            }
            Self::Names(field, words) => included(words, |name| {
                let hit = |s: &str| {
                    name.matches(s)
                        || s.strip_prefix("minecraft:")
                            .is_some_and(|v| name.matches(v))
                };
                match field {
                    Field::Entity => hit(&m.kind.id),
                    Field::Mod => {
                        g.settings.mods.installed.iter().any(|item| hit(&item.id))
                            || (sodium_options::features::enabled("emf")
                                && hit("entity_model_features"))
                            || (sodium_options::features::enabled("etf")
                                && hit("entity_texture_features"))
                    }
                    Field::Dimension => hit(g.dim.id()),
                    Field::Pack => g
                        .settings
                        .resource_packs
                        .iter()
                        .any(|s| hit(s) || s.strip_prefix("file/").is_some_and(hit)),
                    Field::Team => g.mob_team_of(m).is_some_and(|t| hit(&t.name)),
                    Field::Language => hit(&g.settings.language),
                    Field::Weather => {
                        // Client weather packets drive the interpolated levels.
                        // The server timer flags can stay set after /weather clear.
                        let (rain, thunder) = g.world.weather.levels(1.0);
                        if !g.can_have_weather() || rain <= 0.2 {
                            hit("clear")
                        } else if thunder > 0.9 {
                            hit("thunder") || matches!(name, Name::Exact(s) if s == "rain")
                        } else {
                            hit("rain")
                        }
                    }
                    Field::Items => {
                        (0..8).any(|i| m.extra.equipment[i].as_ref().is_some_and(|s| hit(&s.item)))
                    }
                    Field::BiomeTag => {
                        (|| {
                            let Name::Exact(tag) = name else { return None };
                            g.level_biome_in_tag(
                                g.native_level_here()?,
                                &g.biome_name_at(m.position)?,
                                tag,
                            )
                        })() == Some(true)
                    }
                }
            }),
            Self::Blocks(dir, solid, blocks) => {
                let [x, y, z] = coords(m);
                // Limit vertical lookups to one dimension's height and stop at the first matchable state.
                // Begin inside the mob, including water and plants at its feet.
                for step in 0..=384 {
                    let state = g.world.block(x, y.saturating_add(step * dir), z);
                    let Some(block) = g.pack.assets.registry.state(state) else {
                        break;
                    };
                    if matches!(
                        block.name.as_str(),
                        "minecraft:air" | "minecraft:cave_air" | "minecraft:void_air"
                    ) {
                        continue;
                    }
                    if *solid && !g.block_state_solid_render(state).unwrap_or(false) {
                        continue;
                    }
                    return included(blocks, |b| {
                        b.matches(&block.name, |k| block.properties.get(k).map(String::as_str))
                    });
                }
                included(blocks, |b| b.matches("minecraft:air", |_| None))
            }
        }
    }
}
