// Scope the performance graph to gameplay, without patching platform-specific HUD code.
use super::{Game, Screen};
use horizon_client::graphics::Overlay;
thread_local! {
    static SAVED: std::cell::Cell<Option<Overlay>> = const { std::cell::Cell::new(None) };
}
pub fn hide(game: &mut Game<'_>) {
    if !sodium_options::features::enabled("sodium_extra")
        || !sodium_options::features::enabled("hide_menu_hud")
    {
        return;
    }
    if matches!(game.screen, Screen::Options | Screen::Paused) || game.title.is_some() {
        SAVED.set(Some(std::mem::replace(
            &mut game.settings.horizon.overlay,
            Overlay::Off,
        )));
    }
}
pub fn restore(game: &mut Game<'_>) {
    if let Some(mode) = SAVED.take() {
        game.settings.horizon.overlay = mode;
    }
}
