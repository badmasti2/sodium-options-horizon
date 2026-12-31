fn shared_picker(
    packs: Vec<horizon_client::pack_screen::PackInfo>,
) -> Vec<horizon_client::pack_screen::PackInfo> {
    crate::game::sodium_shared::list(packs)
}
