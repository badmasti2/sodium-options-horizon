// The minimap in its corner and the waypoints' labels in the world.
fn atlas_hud(
    game: &crate::game::Game<'_>,
    batch: &mut horizon_client::hud::HudBatch,
    corners: &mut horizon_client::extras_hud::Corners,
) {
    if sodium_options::features::enabled("xaero_minimap") {
        crate::game::atlas_bridge::hud(game, batch, corners);
    }
}
