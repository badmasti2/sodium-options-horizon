fn render(
    game: &Game<'_>,
    camera: glam::DVec3,
    alpha: f64,
    out: &mut Vec<horizon_client_render::render_geometry::Vertex>,
) {
    crate::game::sodium_swing::render(game, camera, alpha, out);
}
