fn effect_hud(
    game: &Game<'_>,
    batch: &mut HudBatch,
    draws: &[horizon_client::hud_layout::GuiDraw],
) {
    crate::game::sodium_duration::hud(game, batch, draws);
}
