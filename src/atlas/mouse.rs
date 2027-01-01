// A button down on the mod's screen: a button's action, a drag of the map,
// or (right button) a waypoint where the map is clicked.
fn atlas_mouse(
    game: &crate::game::Game<'_>,
    screen: &mod_api::ScreenView<'_>,
    button: i32,
    canceled: &mut bool,
) {
    use crate::game::atlas_mod as m;
    if !sodium_options::panel::Panel::Atlas.owns(game.mod_screen()) {
        return;
    }
    *canceled = true;
    let here = crate::game::atlas_bridge::here(game);
    // A mod's screen has no container panel: its rect is the whole window,
    // the size its drawing was laid out for.
    let size = [screen.rect[2], screen.rect[3]];
    let measure = |t: &str| horizon_client::hud::HudBatch::text_width(&game.gui.atlas, t);
    m::with(|s| {
        let (_, widgets) = s.screen(size, screen.mouse, here.as_ref(), &measure);
        s.press(button, screen.mouse, &widgets, here.as_ref());
    });
}
