fn zoomify_overlay_scope(value: bool) -> bool {
    // HudMixin.shouldRenderSpyglassOverlay
    sodium_options::zoomify::hooks::spyglass_overlay(value)
}
