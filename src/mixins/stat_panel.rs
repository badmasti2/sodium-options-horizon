fn stat_panel(game: &mut Game<'_>, batch: &mut HudBatch) -> std::ops::ControlFlow<()> {
    if !sodium_options::features::enabled("better_stats") {
        return std::ops::ControlFlow::Continue(());
    }
    sodium_stats::draw(game, batch);
    std::ops::ControlFlow::Break(())
}
