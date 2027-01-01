fn history_default(chat: &mut Chat) {
    use sodium_options::features::{READING_HISTORY, READING_OLDEST};
    READING_HISTORY.set(chat.scroll != 0);
    if chat.scroll == 0 {
        READING_OLDEST.set(false);
    } else if chat.scroll + chat.lines_per_page(true) == chat.lines.len() {
        READING_OLDEST.set(true);
    }
    // Preserve the startup answer across sessions with a fresh Chat.
    if chat.history_capacity.is_none() {
        let limit = if sodium_options::features::enabled("more_chat_history") {
            sodium_options::features::number("history_size") as u32
        } else {
            DEFAULT_HISTORY_CAPACITY
        };
        chat.configure_history_capacity(limit);
    }
}
