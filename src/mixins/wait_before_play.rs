fn wait_before_play(action: &Action) -> std::ops::ControlFlow<Result<()>> {
    if !matches!(
        action,
        Action::Play { .. } | Action::Create { .. } | Action::Connect { .. } | Action::Quit
    ) {
        return std::ops::ControlFlow::Continue(());
    }
    if crate::game::sodium_quit::active()
        && let Err(error) = crate::game::sodium_quit::wait()
    {
        return std::ops::ControlFlow::Break(Err(error));
    }
    std::ops::ControlFlow::Continue(())
}
