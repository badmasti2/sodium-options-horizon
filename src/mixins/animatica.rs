fn animate(root: &ResourceRoot, sprites: &[RuntimeSprite]) -> std::ops::ControlFlow<ResourceRoot> {
    use std::ops::ControlFlow::{Break, Continue};
    // shortcut: leave other mods' generated sprites to Horizon until
    // the SDK exposes a post-staging hook on this version.
    if !sprites.is_empty() {
        return Continue(());
    }
    match crate::game::sodium_animation::stage(root) {
        Some(staged) => Break(staged),
        None => Continue(()),
    }
}
