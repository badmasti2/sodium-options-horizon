fn world_removal(game: &Game<'_>, next: &ScreenView<'_>) -> std::ops::ControlFlow<ScreenDecision> {
    if crate::game::sodium_worlds::request(game, next.id) {
        return std::ops::ControlFlow::Break(ScreenDecision::Keep);
    }
    std::ops::ControlFlow::Continue(())
}
