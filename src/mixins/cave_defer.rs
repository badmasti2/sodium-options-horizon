fn cave_defer(value: bool) -> bool {
    value && sodium_options::features::cave_visibility()
}
