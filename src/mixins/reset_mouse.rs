fn reset_mouse(game: &Game<'_>, pressed: bool, right: bool) -> std::ops::ControlFlow<Result<()>> {
    if !pressed || right {
        return std::ops::ControlFlow::Continue(());
    }
    crate::game::sodium_key_guard::intercept(game, None)
}
