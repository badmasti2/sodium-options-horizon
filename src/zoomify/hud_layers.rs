fn zoomify_hud_layers(value: bool) -> bool {
    // secondary/HudMixin.preventHudRender
    value && !sodium_options::zoomify::hooks::hud_hidden()
}
