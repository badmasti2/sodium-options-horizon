fn list_wheel(game: &Game<'_>, scroll: [f64; 2], canceled: &mut bool) {
    crate::game::ui_motion::wheel(game, scroll[1], canceled);
}
