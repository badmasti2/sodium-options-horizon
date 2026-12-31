fn ease_finish(game: &Game<'_>, draw: &mut HudBatch) {
    crate::game::slot_transfers::finish(game, draw);
    crate::game::box_previews::draw(game, draw);
    crate::game::ui_motion::finish(draw);
}
