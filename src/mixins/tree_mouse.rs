fn tree_mouse(game: &mut Game<'_>, pressed: bool) -> std::ops::ControlFlow<()> {
    if !sodium_options::features::enabled("better_advancements") {
        return std::ops::ControlFlow::Continue(());
    }
    if !pressed || !sodium_tree::press(game) {
        return std::ops::ControlFlow::Continue(());
    }
    std::ops::ControlFlow::Break(())
}
