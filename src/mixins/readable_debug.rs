fn readable_debug(
    game: &Game<'_>,
    batch: &mut HudBatch,
    size: [u32; 2],
) -> std::ops::ControlFlow<()> {
    if sodium_options::features::enabled("better_f3")
        && crate::game::debug_lines::sodium_debug::draw_better_f3(game, batch, size)
    {
        return std::ops::ControlFlow::Break(());
    }
    std::ops::ControlFlow::Continue(())
}
