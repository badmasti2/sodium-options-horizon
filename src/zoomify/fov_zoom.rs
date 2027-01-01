fn zoomify_fov_zoom(value: f32, partial: f32) -> f32 {
    // CameraMixin.modifyFovWithZoom
    sodium_options::zoomify::hooks::fov(value, partial)
}
