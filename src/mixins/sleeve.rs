// Intercept only the vanilla draw, after any other mod's RenderArm hook.
fn sleeve(
    game: &Game<'_>,
    left: bool,
    base: glam::Mat4,
    light: u32,
    out: &mut Vec<Vertex>,
) -> std::ops::ControlFlow<()> {
    use horizon_client::mobs::{Part, render_model};
    use std::ops::ControlFlow::{Break, Continue};
    if !game.settings.extras.three_d_skin_layers
        || !sodium_options::features::enabled("skin_sleeve")
        || !sodium_options::features::enabled(if left { "skin_left" } else { "skin_right" })
    {
        return Continue(());
    }
    let Some((skin, r, handle, slim)) = game.first_person_arm_skin() else {
        return Continue(());
    };
    let Some(model) = crate::game::sodium_layer_image::model(game, skin, slim, Some(left), || {
        game.res.player_arm(slim, left).as_ref()
    }) else {
        return Continue(());
    };
    let pose = |p: &Part| {
        let mut pose = p.pose;
        pose[3] = 0.;
        pose[4] = 0.;
        pose[5] = if p.name == model.name {
            if left { -0.1 } else { 0.1 }
        } else {
            0.
        };
        pose
    };
    // Horizon starts a fresh hand buffer each frame. Each polygon emits four vertices.
    fn vertex_count(part: &Part) -> usize {
        4 * part.polygons.len() + part.children.iter().map(vertex_count).sum::<usize>()
    }
    let count = vertex_count(&model);
    out.reserve(count);
    let start = out.len();
    render_model(&model, base, &pose, [r.u0, r.v0, r.u1, r.v1], light, 0, out);
    debug_assert_eq!(out.len() - start, count);
    if let Some(handle) = handle {
        let uv = horizon_client::gfx::encode_dynamic_texture_handle(handle);
        for v in &mut out[start..] {
            v.layer = (v.layer & !0xffff) | horizon_client::gfx::DYNAMIC_OPAQUE_OVERLAY;
            v.glint_uv = uv;
        }
    }
    Break(())
}
