fn advancement_tree(game: &mut Game<'_>, batch: &mut HudBatch) -> std::ops::ControlFlow<()> {
    if !sodium_options::features::enabled("better_advancements") {
        return std::ops::ControlFlow::Continue(());
    }
    sodium_tree::draw(game, batch);
    std::ops::ControlFlow::Break(())
}
