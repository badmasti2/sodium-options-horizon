fn grass_change(
    mode: horizon_optifine::better_grass::Mode,
) -> horizon_optifine::better_grass::Mode {
    use horizon_optifine::better_grass::Mode;
    if mode == Mode::Auto {
        Mode::Fancy
    } else {
        mode
    }
}
