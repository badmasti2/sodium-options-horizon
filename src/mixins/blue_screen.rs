fn blue_screen(normal: Option<[f32; 4]>, input: &ScreenInputs) -> Option<[f32; 4]> {
    if sodium_options::soul::local()
        && let Some(r) = input.sprites.get("block/soul_fire_1")
    {
        return Some([r.u0, r.v0, r.u1, r.v1]);
    }
    normal
}
