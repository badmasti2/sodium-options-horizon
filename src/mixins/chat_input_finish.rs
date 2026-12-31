fn chat_input_finish(game: &Game<'_>, batch: &mut HudBatch) {
    crate::game::ui_motion::input_end(game, batch);
}
