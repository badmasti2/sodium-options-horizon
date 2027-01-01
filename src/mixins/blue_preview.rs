fn blue_preview(
    verts: Vec<horizon_client_render::render_geometry::Vertex>,
    gui: glam::Mat4,
    fire: Option<(f32, f32)>,
    sprites: &std::collections::HashMap<String, horizon_client::hud::Rect>,
    wings: &[std::ops::Range<usize>],
    paint: impl FnOnce(
        Vec<horizon_client_render::render_geometry::Vertex>,
        glam::Mat4,
        Option<(f32, f32)>,
        &std::collections::HashMap<String, horizon_client::hud::Rect>,
        &[std::ops::Range<usize>]
    ) -> Vec<(f32, [[f32; 3]; 4], [[f32; 2]; 4], u32, Option<u32>)>,
) -> Vec<(f32, [[f32; 3]; 4], [[f32; 2]; 4], u32, Option<u32>)> {
    if fire.is_none() {
        return paint(verts, gui, fire, sprites, wings);
    }
    crate::game::sodium_fire::with_sprites(sprites, "soul_players", |atlas| {
        paint(verts, gui, fire, atlas, wings)
    })
}
