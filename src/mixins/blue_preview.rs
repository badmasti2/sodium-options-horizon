// The launcher matches the operation signature exactly, including its last comma.
fn blue_preview(
    at: [f64; 3],
    width: f32,
    height: f32,
    cam: glam::DVec3,
    yaw: f32,
    sprites: &std::collections::HashMap<String, horizon_client::hud::Rect>,
    light: u8,
    out: &mut Vec<horizon_client::mesher::Vertex>,
    paint: impl FnOnce(
        [f64; 3],
        f32,
        f32,
        glam::DVec3,
        f32,
        &std::collections::HashMap<String, horizon_client::hud::Rect>,
        u8,
        &mut Vec<horizon_client::mesher::Vertex>
    ) -> (),
) {
    crate::game::sodium_fire::with_sprites(sprites, "soul_players", |atlas| {
        paint(at, width, height, cam, yaw, atlas, light, out)
    });
}
