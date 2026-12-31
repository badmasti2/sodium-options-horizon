fn block_limits(game: &Game<'_>, pos: [i32; 3]) -> std::ops::ControlFlow<bool> {
    use sodium_options::features::{block_limit, block_limits_active};
    use std::ops::ControlFlow::*;
    if !block_limits_active() {
        return Continue(());
    }
    let state = game.world.drawn_block(pos[0], pos[1], pos[2]);
    let range = block_limit(&game.res.facts().get(state).name);
    if range > 0
        && let Some([x, y, z]) = game.eye_position()
    {
        let delta = glam::DVec3::from(pos.map(|v| v as f64 + 0.5)) - glam::DVec3::new(x, y, z);
        if delta.length_squared() > f64::from(range * range) {
            return Break(false);
        }
    }
    Continue(())
}
