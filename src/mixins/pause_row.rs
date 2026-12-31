fn pause_row(icons: [(f32, f32, &'static str); 4]) -> [(f32, f32, &'static str); 4] {
    let mut icons = icons;
    if !sodium_options::features::enabled("mod_menu") {
        return icons;
    }
    // Center a fifth 20px icon with the same 4px spacing. Drawing and clicks share this layout.
    for icon in &mut icons {
        icon.0 -= 12.;
    }
    icons
}
