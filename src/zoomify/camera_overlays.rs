fn zoomify_camera_overlays() -> std::ops::ControlFlow<Option<f32>> {
    // secondary/HudMixin.preventHudRender: the camera overlays are part of the HUD.
    if sodium_options::zoomify::hooks::hud_hidden() { std::ops::ControlFlow::Break(None) } else { std::ops::ControlFlow::Continue(()) }
}
