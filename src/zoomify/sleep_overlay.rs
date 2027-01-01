fn zoomify_sleep_overlay(value: Vec<horizon_client::hud_layout::GuiDraw>) -> Vec<horizon_client::hud_layout::GuiDraw> {
    // secondary/HudMixin.preventHudRender
    if sodium_options::zoomify::hooks::hud_hidden() { Vec::new() } else { value }
}
