fn hotbar_outline(game: &Game<'_>, layer: &str, draw: &mut HudBatch) {
    if layer == "minecraft:hotbar" {
        crate::game::ui_motion::hotbar(game, draw);
    }
}
