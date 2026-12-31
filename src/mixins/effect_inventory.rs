fn effect_inventory(
    game: &Game<'_>,
    batch: &mut HudBatch,
    origin: (f32, f32),
    width: i32,
) -> std::ops::ControlFlow<Option<Vec<(Text, u32)>>> {
    if !sodium_options::features::enabled("bar_inventory") {
        return std::ops::ControlFlow::Continue(());
    }
    // Paint and tooltip both borrow the panels. The mod SDK cannot pass this
    // borrowed result through an AFTER_CALL hook.
    let space = Game::effects_space(batch, [origin.0, origin.1], width as f32);
    let layout = game.built_container(batch).map_or_else(
        || inventory_effects::EffectsLayout::vanilla(space.available()),
        |layout| layout.effects_layout,
    );
    let panels = game.effect_panels(&space, &layout);
    let hover = inventory_effects::paint(
        batch,
        &game.gui.atlas,
        &panels,
        game.cursor.pixel_i32().into(),
    );
    crate::game::sodium_duration::inventory(game, batch, &panels);
    std::ops::ControlFlow::Break(hover.map(|p| game.effect_tooltip(batch, p)))
}
