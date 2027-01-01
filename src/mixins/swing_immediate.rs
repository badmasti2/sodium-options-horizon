fn mask(
    uploads: Vec<((i32, i32, i32), horizon_client::mesher::SectionMesh)>,
) -> Vec<((i32, i32, i32), horizon_client::mesher::SectionMesh)> {
    let mut uploads = uploads;
    crate::game::sodium_swing::prepare(&mut uploads);
    uploads
}
