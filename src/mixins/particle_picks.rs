fn particle_picks(
    picks: &mut Option<Vec<horizon_client::animate_tick::AnimatePick>>,
    game: &Game<'_>,
) {
    if picks.is_none()
        && game.settings.particles < 2
        && sodium_options::features::enabled("visuality")
    {
        *picks = Some(Vec::with_capacity(1334));
    }
}
