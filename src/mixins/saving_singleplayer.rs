fn saving_singleplayer(local: bool) -> bool {
    local || crate::game::sodium_quit::active()
}
