fn hide_on_options(
    game: &Game<'_>,
    overlay: horizon_client::graphics::Overlay,
) -> horizon_client::graphics::Overlay {
    if game.screen == Screen::Options || game.title.is_some() {
        horizon_client::graphics::Overlay::Off
    } else {
        overlay
    }
}
