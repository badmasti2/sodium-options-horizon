fn reset_key(game: &Game<'_>, key: KeyCode) -> std::ops::ControlFlow<Result<()>> {
    crate::game::sodium_key_guard::intercept(game, Some(key))
}
