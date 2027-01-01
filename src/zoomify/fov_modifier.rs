fn zoomify_fov_modifier(result: f32) -> f32 {
    // AbstractClientPlayerEntityMixin: `tick_fov` sends both the own and the spectated player's modifier through here.
    sodium_options::zoomify::hooks::field_of_view_modifier(result)
}
