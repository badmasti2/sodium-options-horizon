fn f3_bossbar(game: &Game<'_>) -> std::ops::ControlFlow<()> {
    if game.debug
        && sodium_options::features::enabled("better_f3")
        && sodium_options::features::enabled("debug_bossbar")
    {
        return std::ops::ControlFlow::Break(());
    }
    std::ops::ControlFlow::Continue(())
}
