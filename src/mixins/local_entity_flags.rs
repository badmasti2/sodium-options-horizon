fn local_entity_flags(game: &Game<'_>, mob: &Mob) {
    crate::game::sodium_rules::observe_local(game, mob);
}
