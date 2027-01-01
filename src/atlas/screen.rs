// Draws the mod's own screen: the world map, the list or the form.
fn atlas_screen(
    game: &crate::game::Game<'_>,
    batch: &mut horizon_client::hud::HudBatch,
    screen: &mod_api::ScreenView<'_>,
) {
    use crate::game::atlas_mod as m;
    if !sodium_options::panel::Panel::Atlas.owns(game.mod_screen()) {
        return;
    }
    let here = crate::game::atlas_bridge::here(game);
    let size = [batch.width, batch.height];
    let measure = |t: &str| horizon_client::hud::HudBatch::text_width(&game.gui.atlas, t);
    let (mut draws, _) = m::with(|s| s.screen(size, screen.mouse, here.as_ref(), &measure));
    let enabled = sodium_options::features::enabled;
    if enabled("map_hover_biome")
        && let Some((pos, cave)) = m::with(|s| (s.mode == m::Mode::Map).then(|| {
            (s.map_block(screen.mouse, here.as_ref()), s.cut != m::Cut::Surface)
        }))
        // Old Atlas tiles carry heights and colours but no biome registry IDs.
        && game.world.chunks.contains_key(&(pos[0] >> 4, pos[2] >> 4))
        && let Some(id) = game.biome_name_at_block(pos)
    {
        let biome = m::biome_label(&id);
        let x = ((size[0] - measure(&biome)) * 0.5).round();
        let y = if cave { 26. } else if enabled("world_coords") { 15. } else { 4. };
        draws.push(m::Draw::Text(biome, [x, y], 0xffffff, true));
    }
    crate::game::atlas_bridge::paint(game, batch, draws);
}
