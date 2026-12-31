fn f3_crosshair(game: &Game<'_>) -> std::ops::ControlFlow<bool> {
    if game.debug
        && sodium_options::features::enabled("better_f3")
        && sodium_options::features::enabled("debug_crosshair")
    {
        return std::ops::ControlFlow::Break(false);
    }
    std::ops::ControlFlow::Continue(())
}
