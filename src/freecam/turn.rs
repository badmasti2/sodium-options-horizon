fn freecam_turn(xo: f64, yo: f64) -> ::core::ops::ControlFlow<()> {
    if sodium_options::features::enabled("freecam") && sodium_options::freecam::turn(xo, yo) {
        ::core::ops::ControlFlow::Break(())
    } else {
        ::core::ops::ControlFlow::Continue(())
    }
}
