fn zoomify_scroll_zoom(steps: [i32; 2], result: bool) -> bool {
    // MouseMixin.scrollStepCounter
    result || sodium_options::zoomify::hooks::scroll(steps[0] + steps[1])
}
