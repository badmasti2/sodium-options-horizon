fn entity_rule_matches(due: bool, game: &mut Game<'_>, id: u32, textures: &horizon_optifine::random_textures::RandomTextures) -> bool {
    if !due || !crate::game::sodium_rules::active() {
        return due;
    }
    let Some(index) = game.mob_index.find(&game.mobs, id) else {return true;};
    let m = &game.mobs[index];
    let seed = seed(m, game.persist.uuids.get(&m.id).copied());
    let Some(seen) = crate::game::sodium_rules::refresh(game, m, seed, || game.seen_at(m.position)) else {
        return true;
    };
    let worn = worn_equipment_layers(m, game.res.items(), &game.armor_stand_assets);
    let mob = &mut game.mobs[index];
    // Rebuild only the visual choice. Preserve Horizon’s seed, gear and recheck cadence.
    mob.random_textures = Default::default();
    mob.random_textures.due(textures, mob.id);
    choose(mob, textures, game.res.mob_data(), &worn, Some(seen), seed, &|id| game.persist.uuids.get(&id).copied());
    false
}
