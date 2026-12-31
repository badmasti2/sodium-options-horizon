fn tree_zoom(game: &mut Game<'_>, amount: f32) -> std::ops::ControlFlow<()> {
    if !sodium_options::features::enabled("better_advancements") {
        return std::ops::ControlFlow::Continue(());
    }
    sodium_tree::zoom(game, amount);
    std::ops::ControlFlow::Break(())
}
