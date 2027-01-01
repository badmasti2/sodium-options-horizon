// While playing: the map key (M) opens the world map, the create key (B) the
// new waypoint form where the player stands, the list key (U) the list, the
// settings key (Y) the settings screen.
fn atlas_key(
    game: &mut crate::game::Game<'_>,
    key: &str,
    action: mod_api::KeyAction,
    modifiers: u32,
) {
    use crate::game::atlas_mod as m;
    use sodium_options::features::enabled;
    let mini = enabled("xaero_minimap");
    let world = enabled("world_map");
    let pressed = match action {
        mod_api::KeyAction::Press => true,
        mod_api::KeyAction::Release => false,
        _ => return,
    };
    if !mini && !world {
        return;
    }
    if key == "key.keyboard.tab" {
        m::with(|s| s.tab_held = pressed);
        return;
    }
    let matches = |id| game.key_mapping_matches(m::ID, id, key, modifiers);
    if mini && enabled("mini_big") && matches(m::KEY_ENLARGE) {
        if !pressed || game.screen == crate::game::Screen::Playing {
            m::with(|s| s.enlarge_key(pressed));
        }
        return;
    }
    if !pressed || game.title.is_some() {
        return;
    }
    let create = matches(m::KEY_CREATE);
    // The post-input hook runs after Horizon opens the emote wheel on B.
    if create && game.screen == crate::game::Screen::Overlay("emote_wheel") {
        game.close_overlay();
    }
    if game.screen != crate::game::Screen::Playing {
        return;
    }
    let matches = |id| game.key_mapping_matches(m::ID, id, key, modifiers);
    let Some(here) = crate::game::atlas_bridge::here(game) else {
        return;
    };
    if matches(m::KEY_TEMP) {
        m::with(|s| s.add_temporary(&here));
        return;
    }
    if mini && (matches(m::KEY_ZOOM_IN) || matches(m::KEY_ZOOM_OUT)) {
        m::with(|s| s.zoom_key(matches(m::KEY_ZOOM_IN)));
        return;
    }
    let map = world && matches(m::KEY_MAP);
    let settings = matches(m::KEY_SETTINGS);
    if !map && !create && !settings && !matches(m::KEY_LIST) {
        return;
    }
    m::with(|s| {
        if map {
            s.open_map(Some(&here), m::key_char(key));
        } else if settings {
            s.open_settings(m::Page::Main);
            s.skip_char = m::key_char(key);
        } else if create {
            s.open_create(&here, m::Back::Game, m::key_char(key));
        } else {
            s.open_list(m::key_char(key));
        }
    });
    if game.mod_screen_open(m::ID) {
        sodium_options::panel::Panel::Atlas.select();
    } else {
        m::with(|s| s.reset());
    }
}
