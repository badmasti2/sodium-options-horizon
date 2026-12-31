fn visual_effects(
    game: &mut Game<'_>,
    picks: &[horizon_client::animate_tick::AnimatePick],
) -> std::ops::ControlFlow<()> {
    crate::game::sodium_particles::tick(game, picks);
    if mod_api::__private::listened(mod_api::HookId::BlockAnimateTick) {
        std::ops::ControlFlow::Continue(())
    } else {
        std::ops::ControlFlow::Break(())
    }
}
