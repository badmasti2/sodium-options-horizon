//! Native fire still determines ignition, immunity, duration and extinguishing.
//! Keep only the origin of a currently burning entity. No save-format additions.
use crate::features::enabled;
use mod_api::{
    BlockPart, EntityInsideEvent, LevelRandomHost, LivingIncomingDamageEvent, ServerHost,
};
use std::{
    cell::Cell,
    collections::HashSet,
    sync::{
        LazyLock, Mutex,
        atomic::{AtomicBool, Ordering},
    },
};

static MARKS: LazyLock<Mutex<HashSet<u32>>> = LazyLock::new(Mutex::default);
static ANY: AtomicBool = AtomicBool::new(false);
thread_local! {
    static FLAME:Cell<bool>=const{Cell::new(false)};
    static LOCAL:Cell<u32>=const{Cell::new(0)};
}

fn edit(f: impl FnOnce(&mut HashSet<u32>)) {
    let mut marks = MARKS.lock().unwrap_or_else(|e| e.into_inner());
    f(&mut marks);
    ANY.store(!marks.is_empty(), Ordering::Release);
}
pub fn clear() {
    edit(HashSet::clear);
}
pub fn mark(id: u32) {
    edit(|m| {
        m.insert(id);
    });
}
pub fn remove(id: u32) {
    if ANY.load(Ordering::Acquire) {
        edit(|m| {
            m.remove(&id);
        });
    }
}
pub fn has(id: u32) -> bool {
    ANY.load(Ordering::Acquire)
        && MARKS
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .contains(&id)
}

pub struct Contact(pub bool);
#[mod_api::horizon_part]
impl BlockPart for Contact {
    fn entity_inside(&self, host: &mut dyn LevelRandomHost, e: &mut EntityInsideEvent<'_>) {
        if host.is_client_side() || !enabled("soul_fire") {
            return;
        }
        if self.0 {
            mark(e.entity as u32);
        } else {
            remove(e.entity as u32);
        }
    }
}
pub fn damage(e: &mut LivingIncomingDamageEvent<'_>) {
    if !enabled("soul_fire") || e.cancelled {
        return;
    }
    let id = e.entity as u32;
    match e.source.damage_type {
        "minecraft:in_fire" => {
            if e.container.original() >= 2. {
                mark(id);
            } else {
                remove(id);
            }
        }
        "minecraft:lava" => remove(id),
        "minecraft:on_fire" if has(id) && enabled("soul_damage") => {
            let _ = e
                .container
                .scale_original(crate::features::number("soul_scale") as f32 / 100.);
        }
        "minecraft:arrow" | "minecraft:mob_attack" | "minecraft:mob_attack_no_aggro"
            if enabled("soul_spread") =>
        {
            if enabled(if e.source.damage_type == "minecraft:arrow" {
                "soul_arrow_transfer"
            } else {
                "soul_mob_transfer"
            }) && has(e.source.direct as u32)
            {
                mark(id);
            }
        }
        _ => {}
    }
}
pub fn finish_tick(host: &dyn ServerHost) {
    if !ANY.load(Ordering::Acquire) {
        return;
    }
    if !enabled("soul_fire") {
        clear();
        return;
    }
    // Access the level outside the lock. Other dimensions do not resolve this ID.
    let ids = MARKS
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .iter()
        .copied()
        .collect::<Vec<_>>();
    for id in ids {
        if let Some(entity) = host.entity(id)
            && entity.is_on_fire(host) == Some(false)
        {
            // Players count up from -20 while in the block. The client can already
            // show flames during that interval. Leaving before ignition resets to -20.
            if !matches!(entity.fire_ticks(host), Some(-19..=-1)) {
                remove(id);
            }
        }
    }
}
pub fn set_player(id: i32) {
    LOCAL.set(id as u32);
}
pub fn local() -> bool {
    has(LOCAL.get()) && enabled("soul_first") && enabled("soul_fire") && enabled("soul_visual")
}
pub fn select(id: u32) {
    FLAME.set(has(id) && enabled("soul_fire") && enabled("soul_visual"));
}
pub fn selected() -> bool {
    FLAME.get()
}

// Use ordinary enchantment definitions so the anvil and enchant command resolve
// the names through Horizon. World packs can override either definition.
pub fn enchantments(e: &mut mod_api::DataPackFilesEvent<'_>) {
    let active = enabled("soul_fire") && enabled("soul_enchantments");
    for (key,file) in [
        ("enchantment/sodium_options:soul_fire_aspect",br##"{
            "description":{"text":"Soul Fire Aspect"},
            "supported_items":"#minecraft:enchantable/fire_aspect",
            "primary_items":"#minecraft:enchantable/sweeping",
            "exclusive_set":["minecraft:fire_aspect"],
            "weight":2,"max_level":2,"anvil_cost":4,"slots":["mainhand"],
            "min_cost":{"base":10,"per_level_above_first":20},
            "max_cost":{"base":60,"per_level_above_first":20},
            "effects":{"minecraft:post_attack":[
                {"enchanted":"attacker","affected":"victim","effect":{"type":"minecraft:ignite",
                    "duration":{"type":"minecraft:linear","base":4,"per_level_above_first":4}}},
                {"enchanted":"attacker","affected":"victim","effect":{"type":"sodium_options:soul_ignite"}}
            ]}
        }"##.as_slice()),
        ("enchantment/sodium_options:soul_flame",br##"{
            "description":{"text":"Soul Flame"},
            "supported_items":"#minecraft:enchantable/bow",
            "exclusive_set":["minecraft:flame"],
            "weight":2,"max_level":1,"anvil_cost":4,"slots":["mainhand"],
            "min_cost":{"base":20,"per_level_above_first":0},
            "max_cost":{"base":50,"per_level_above_first":0},
            "effects":{"minecraft:projectile_spawned":[{"effect":{"type":"minecraft:ignite","duration":100}}]}
        }"##.as_slice()),
        ("tags/minecraft:enchantment/treasure",br#"{"values":["sodium_options:soul_fire_aspect","sodium_options:soul_flame"]}"#),
        ("tags/minecraft:enchantment/smelts_loot",br#"{"values":["sodium_options:soul_fire_aspect"]}"#),
    ] {
        if active {
            e.files.push((key.to_owned(),file.to_vec()));
        } else if key.starts_with("enchantment/") {
            // Keep existing items readable while disabling the effects and new eligibility.
            let description=if key.ends_with("soul_flame") {"Soul Flame"} else {"Soul Fire Aspect"};
            let dormant=r#"{"description":{"text":"NAME"},"supported_items":[],"weight":1,"max_level":2,"anvil_cost":4,"slots":["mainhand"],"min_cost":{"base":1,"per_level_above_first":0},"max_cost":{"base":1,"per_level_above_first":0},"effects":{}}"#;
            e.files.push((key.to_owned(),dormant.replace("NAME",description).into_bytes()));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ordinary_and_extinguished_entities_are_not_blue() {
        mark(19);
        mark(20);
        set_player(19);
        assert!(local());
        select(21);
        assert!(!selected());
        remove(19);
        assert!(!local());
        assert!(has(20));
        clear();
        assert!(!has(20));
    }
}
