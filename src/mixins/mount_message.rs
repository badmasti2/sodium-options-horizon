fn begin_message(layer: &str, draw: &mut HudBatch) {
    crate::game::ui_motion::hud_layer(layer, draw, true);
}
