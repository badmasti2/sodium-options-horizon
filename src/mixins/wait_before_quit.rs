fn wait_before_quit(quit: bool) -> std::ops::ControlFlow<Result<()>> {
    if !quit {
        return std::ops::ControlFlow::Continue(());
    }
    if crate::game::sodium_quit::active()
        && let Err(error) = crate::game::sodium_quit::wait()
    {
        return std::ops::ControlFlow::Break(Err(error));
    }
    std::ops::ControlFlow::Continue(())
}
