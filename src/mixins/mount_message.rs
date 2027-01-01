fn begin_message(layer: &str, draw: &mut HudBatch) {
    if matches!(
        layer,
        "minecraft:selected_item_name" | "minecraft:overlay_message"
    ) {
        crate::game::ui_motion::mount_message(draw, true);
    }
}
