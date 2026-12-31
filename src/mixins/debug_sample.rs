fn debug_sample(game: &Game<'_>, feet: [i32; 3]) {
    if sodium_options::features::enabled("better_f3") {
        sodium_debug::sample_server(game, feet);
    }
}
