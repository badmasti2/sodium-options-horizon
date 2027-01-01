fn zoomify_look_time(value: f64) -> f64 {
    // MouseMixin.modifyCinematicSmoothness: the smoother's time step is this frame's time minus the last one's.
    sodium_options::zoomify::hooks::look_time(value)
}
