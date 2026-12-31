fn cave_visibility(game: &mut Game<'_>, camera: glam::DVec3) -> std::ops::ControlFlow<bool> {
    use std::ops::ControlFlow::*;
    if sodium_options::features::cave_visibility() {
        return Continue(());
    }
    game.wake_hidden_meshes(camera, false);
    Break(false)
}
