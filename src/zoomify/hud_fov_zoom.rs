fn zoomify_hud_fov_zoom(partial: f32, result: f32) -> f32 {
    // CameraMixin.modifyHudFovWithZoom
    sodium_options::zoomify::hooks::hud_fov(result, partial)
}
