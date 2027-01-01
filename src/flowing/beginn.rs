fn flowing_beginn(m: &Mob, out: &mut Vec<horizon_client_render::render_geometry::Vertex>) {
    if !sodium_options::features::enabled("flowing_capes") { return; }
    sodium_options::flowing::beginnt(out.len(), (m.id, ::core::ptr::from_ref(out) as usize));
}
