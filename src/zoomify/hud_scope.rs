fn zoomify_hud_scope(value: bool) -> bool {
    // HudMixin.shouldRenderSpyglassOverlay
    sodium_options::zoomify::hooks::spyglass_overlay(value)
}
