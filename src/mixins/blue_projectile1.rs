fn blue_projectile1(
    normal: Option<horizon_client::hud::Rect>,
    atlas: &horizon_client::hud::HudAtlas,
) -> Option<horizon_client::hud::Rect> {
    if sodium_options::soul::selected() && sodium_options::features::enabled("soul_arrows") {
        atlas.sprites.get("block/soul_fire_1").copied().or(normal)
    } else {
        normal
    }
}
