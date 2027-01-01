// A bundled panel opened from our gear keeps the existing option page
// and search state. A key-bound panel uses Horizon's normal close path.
fn zoomify_close_config_screen(game: &mut Game<'_>) -> ::core::ops::ControlFlow<()> {
    let ours = game.screen == Screen::Mod && game.native_mod_screen.as_deref() == Some(sodium_options::zoomify::MODID);
    if !ours || !sodium_options::panel::Panel::take_return() {
        return ::core::ops::ControlFlow::Continue(());
    }
    game.set_screen(Screen::Options);
    if game.screen != Screen::Mod {
        game.native_mod_screen = None;
    }
    ::core::ops::ControlFlow::Break(())
}
