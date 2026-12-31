fn save_in_background(game: &mut Game<'_>) -> std::ops::ControlFlow<Result<bool>> {
    if game.integrated.is_some()
        && game.pending_save.as_ref().is_some_and(|s| {
            s.close
                && !s.quit
                && s.reply.is_none()
                && !s.disconnecting()
                && matches!(s.stage, Stage::Server)
        })
        && !game.pending_mod_export()
        && !game.options.split_guest
        && sodium_options::features::enabled("fast_quit")
        && !crate::game::sodium_quit::active()
    {
        return std::ops::ControlFlow::Break(crate::game::sodium_quit::leave(game));
    }
    std::ops::ControlFlow::Continue(())
}
