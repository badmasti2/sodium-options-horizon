fn f3_sidebar(game: &Game<'_>) -> std::ops::ControlFlow<()> {
    if game.debug
        && sodium_options::features::enabled("better_f3")
        && sodium_options::features::enabled("debug_sidebar")
    {
        return std::ops::ControlFlow::Break(());
    }
    std::ops::ControlFlow::Continue(())
}
