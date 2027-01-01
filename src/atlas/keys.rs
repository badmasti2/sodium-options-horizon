// Keys over the mod's screen are all the mod's: typing, Tab, Enter, Escape,
// arrows, and the mod's own keys.
fn atlas_keys(game: &crate::game::Game<'_>, key: &str, modifiers: u32, canceled: &mut bool) {
    use crate::game::atlas_mod as m;
    if !sodium_options::panel::Panel::Atlas.owns(game.mod_screen()) {
        return;
    }
    *canceled = true;
    let here = crate::game::atlas_bridge::here(game);
    let map = game
        .mod_key(m::ID, m::KEY_MAP)
        .map_or_else(|| m::DEFAULT_MAP.to_owned(), |pair| pair.0);
    let create = game
        .mod_key(m::ID, m::KEY_CREATE)
        .map_or_else(|| m::DEFAULT_CREATE.to_owned(), |pair| pair.0);
    let list = game
        .mod_key(m::ID, m::KEY_LIST)
        .map_or_else(|| m::DEFAULT_LIST.to_owned(), |pair| pair.0);
    let settings = game
        .mod_key(m::ID, m::KEY_SETTINGS)
        .map_or_else(|| m::DEFAULT_SETTINGS.to_owned(), |pair| pair.0);
    let shift = modifiers & 1 != 0;
    m::with(|s| s.key(key, shift, here.as_ref(), [&map, &create, &list, &settings]));
}
