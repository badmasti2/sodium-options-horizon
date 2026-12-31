fn inventory_background(game: &Game<'_>) -> std::ops::ControlFlow<()> {
    if matches!(
        game.screen,
        crate::game::Screen::Inventory | crate::game::Screen::Creative
    ) && sodium_options::features::enabled("inv_background")
    {
        return std::ops::ControlFlow::Break(());
    }
    std::ops::ControlFlow::Continue(())
}
