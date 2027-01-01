fn animate(root: &ResourceRoot, sprites: &[RuntimeSprite]) -> std::ops::ControlFlow<ResourceRoot> {
    // Let the original function validate and stage other mods' sprites exactly once.
    thread_local! { static STAGING: std::cell::Cell<bool> = const { std::cell::Cell::new(false) }; }
    let root = if sprites.is_empty() {
        root.clone()
    } else {
        if STAGING.replace(true) { return std::ops::ControlFlow::Continue(()); }
        let staged = crate::game::client_reload::stage_runtime_sprites(root.clone(), sprites);
        STAGING.set(false);
        staged
    };
    std::ops::ControlFlow::Break(crate::game::sodium_animation::stage(root))
}
