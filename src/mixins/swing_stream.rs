fn mask(
    uploads: (
        Vec<((i32, i32, i32), horizon_client::mesher::SectionMesh)>,
        Vec<std::sync::Arc<horizon_client::chunk::Chunk>>
    ),
) -> (
    Vec<((i32, i32, i32), horizon_client::mesher::SectionMesh)>,
    Vec<std::sync::Arc<horizon_client::chunk::Chunk>>
) {
    let mut uploads = uploads;
    crate::game::sodium_swing::prepare(&mut uploads.0);
    uploads
}
