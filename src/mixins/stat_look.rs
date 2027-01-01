fn stat_look(value: (f32, f32), game: &Game<'_>, x0: f32, y0: f32, x1: f32, y1: f32) -> (f32, f32) {
    use sodium_options::features::enabled;
    if game.screen == crate::game::Screen::Stats
        && enabled("better_stats")
        && !enabled("stat_follow")
    {
        ((x0 + x1) * 0.5, (y0 + y1) * 0.5)
    } else {
        value
    }
}
