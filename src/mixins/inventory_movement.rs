fn inventory_movement(game: &Game<'_>, input: &mut horizon_client::sprint::Keys) {
    use crate::game::Screen;
    use sodium_options::features::enabled;
    if !matches!(game.screen, Screen::Inventory | Screen::Creative)
        || !enabled("inv_move")
        || game.dialog_open()
        || game.title.is_some()
        || game.remote_loading()
        || game.mod_browser_typing()
        || (game.screen == Screen::Creative
            && (!enabled("inv_creative") || game.creative_screen.tab().search))
        || (game.screen == Screen::Inventory
            && (game.recipe_search_focused() || game.station_typing()))
    {
        return;
    }
    let held = |id| game.mapped_key_down(id);
    input.forward = held("key.forward");
    input.backward = held("key.back");
    input.left = held("key.left");
    input.right = held("key.right");
    input.jump = enabled("inv_jump") && held("key.jump");
    input.sprint = enabled("inv_sprint") && held("key.sprint");
    // Shift-clicking should not start sneaking on the ground.
    input.shift = held("key.sneak")
        && game
            .player
            .as_ref()
            .is_some_and(|p| p.flying || p.pose == horizon_client::pose::Pose::Crouching);
}
