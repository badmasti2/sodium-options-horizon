// Recipe cards retain their native artwork, timing and relative slot distance.
fn recipe_position(y: f32, game: &Game<'_>) -> f32 {
    if !sodium_options::features::enabled("fancy_toasts")
        || game.screen != crate::game::Screen::Playing
    {
        return y;
    }
    let start = crate::game::ui_motion::top_corners(game)[1];
    if start <= 0. {
        return y;
    }
    let height = game.toast_slots_used().checked_ilog2().map_or(0, |i| (i + 1) * 32);
    y + start.min((game.gui_size().1 - height as f32).max(0.))
}
