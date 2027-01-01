fn zoomify_look_options(value: LookOptions) -> LookOptions {
    // MouseMixin.smoothCameraIfZoom and shouldApplySpyglassSensitivity: what `turnPlayer` reads.
    // MouseMixin.applyRelativeSensitivity: the option that gives the divided sensitivity.
    let mut look = value;
    look.smooth_camera = sodium_options::zoomify::hooks::smooth_camera(look.smooth_camera);
    look.scoping = sodium_options::zoomify::hooks::spyglass_sensitivity(look.scoping);
    look.sensitivity = sodium_options::zoomify::hooks::sensitivity(look.sensitivity);
    look
}
