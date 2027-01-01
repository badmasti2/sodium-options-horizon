// Recipe cards retain their native artwork, timing and relative slot distance.
fn recipe_position(done: (), game: &Game<'_>, batch: &mut HudBatch, index: usize) {
    let _ = done;
    if !game.adv.toasts[index].is_recipe() {
        return;
    }
    if !sodium_options::features::enabled("fancy_toasts")
        || game.screen != crate::game::Screen::Playing
    {
        return;
    }
    let start = crate::game::ui_motion::top_corners(game)[1];
    if start <= 0. {
        return;
    }
    let height = game
        .toast_slots_used()
        .checked_ilog2()
        .map_or(0, |i| (i + 1) * 32);
    let dy = start.min((game.gui_size().1 - height as f32).max(0.));
    for vertex in batch
        .vertices
        .iter_mut()
        .skip(crate::game::ui_motion::TOAST_START.get())
    {
        vertex.pos[1] += dy;
    }
}
