fn inventory_background(game: &Game<'_>) -> std::ops::ControlFlow<()> {
    use sodium_options::features::enabled;
    if enabled("inv_move")
        && enabled("inv_background")
        && match game.screen {
            crate::game::Screen::Inventory => enabled("inv_normal"),
            crate::game::Screen::Creative => enabled("inv_creative"),
            _ => false,
        }
    {
        return std::ops::ControlFlow::Break(());
    }
    std::ops::ControlFlow::Continue(())
}
