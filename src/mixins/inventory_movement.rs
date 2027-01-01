fn inventory_movement(game: &Game<'_>, input: &mut horizon_client::sprint::Keys) {
    use crate::game::Screen;
    use sodium_options::features::enabled;
    if !matches!(game.screen, Screen::Inventory | Screen::Creative)
        || !enabled("inv_move")
        || game.dialog_open()
        || game.title.is_some()
        || game.remote_loading()
        || game.mod_browser_typing()
        || sodium_options::jei::taking_input()
        || (game.screen == Screen::Creative
            && (!enabled("inv_creative") || game.creative_screen.tab().search))
        || (game.screen == Screen::Inventory
            && (!enabled("inv_normal") || game.recipe_search_focused() || game.station_typing()))
    {
        return;
    }
    let held = |id| game.mapped_key_down(id);
    input.forward = enabled("inv_forward") && held("key.forward");
    input.backward = enabled("inv_forward") && held("key.back");
    input.left = enabled("inv_strafe") && held("key.left");
    input.right = enabled("inv_strafe") && held("key.right");
    input.jump = enabled("inv_jump") && held("key.jump");
    input.sprint = enabled("inv_sprint") && held("key.sprint");
    // Shift-clicking should not start sneaking on the ground.
    input.shift = held("key.sneak")
        && match sodium_options::features::number("inv_sneak") {
            1 => true,
            2 => false,
            _ => game
                .player
                .as_ref()
                .is_some_and(|p| p.flying || p.pose == horizon_client::pose::Pose::Crouching),
        };
}
