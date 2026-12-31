fn animate(root: &ResourceRoot, sprites: &[RuntimeSprite]) -> std::ops::ControlFlow<ResourceRoot> {
    // shortcut: preserve other mods' runtime sprites until Horizon exposes a post-stitch input.
    if !sprites.is_empty() {
        return std::ops::ControlFlow::Continue(());
    }
    std::ops::ControlFlow::Break(crate::game::sodium_animation::stage(root.clone()))
}
