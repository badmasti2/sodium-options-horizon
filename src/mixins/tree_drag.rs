fn tree_drag(game: &mut Game<'_>, dx: f64, dy: f64) -> std::ops::ControlFlow<()> {
    if !sodium_options::features::enabled("better_advancements") {
        return std::ops::ControlFlow::Continue(());
    }
    if let Some((x, y)) = game.adv_ui.scroll.as_mut() {
        *x += dx;
        *y += dy;
    }
    std::ops::ControlFlow::Break(())
}
