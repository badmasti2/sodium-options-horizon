fn soul_bow(id: u32, stack: &ItemStack) {
    if sodium_options::features::enabled("soul_fire")
        && sodium_options::features::enabled("soul_enchantments")
        && stack
            .all_enchantments()
            .iter()
            .any(|(key, level)| &**key == "sodium_options:soul_flame" && *level > 0)
    {
        sodium_options::soul::mark(id);
    }
}
