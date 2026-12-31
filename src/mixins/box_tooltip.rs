fn box_tooltip(game: &Game<'_>, stack: &ItemStack, x: f32, y: f32) -> std::ops::ControlFlow<()> {
    if crate::game::box_previews::tooltip(game, stack, x, y) {
        std::ops::ControlFlow::Break(())
    } else {
        std::ops::ControlFlow::Continue(())
    }
}
