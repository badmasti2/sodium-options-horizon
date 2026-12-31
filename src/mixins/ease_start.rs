fn ease_start(game: &Game<'_>, draw: &mut HudBatch, screen: &ScreenView<'_>) {
    if screen.id == "paused" {
        let button = game.pause_menu.then(|| {
            let (x, y, _) = game
                .built_pause(draw.width, draw.height)
                .map(|layout| layout.icons[3])
                .unwrap_or_else(|| game.pause_layout(draw.width, draw.height).icons[3]);
            [x + 24., y, 20., 20.]
        });
        sodium_options::set_pause_button(button);
    }
    crate::game::slot_transfers::start(screen.id, screen.slots as usize);
    crate::game::box_previews::begin(game, screen.slots as usize);
    crate::game::ui_motion::begin(game, draw, screen.id, screen.slots as usize);
}
