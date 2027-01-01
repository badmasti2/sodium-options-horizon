fn hotbar_outline(game: &Game<'_>, layer: &str, draw: &mut HudBatch) {
    if layer == "minecraft:hotbar" {
        crate::game::ui_motion::hotbar(game, draw);
    } else if matches!(layer, "minecraft:selected_item_name" | "minecraft:overlay_message") {
        crate::game::ui_motion::mount_message(draw, false);
    }
}
