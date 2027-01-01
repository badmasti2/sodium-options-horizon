fn zoomify_view_bobbing(value: f32) -> f32 {
    // CameraMixin.modifyBobbingIntensity
    sodium_options::zoomify::hooks::bob(value)
}
