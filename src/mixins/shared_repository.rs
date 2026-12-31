fn shared_repository(packs: Vec<std::sync::Arc<DataPack>>) -> Vec<std::sync::Arc<DataPack>> {
    crate::game::sodium_shared::add(packs)
}
