fn history_default(chat: &mut Chat) {
    // Preserve the startup answer across sessions with a fresh Chat.
    if chat.history_capacity.is_none() {
        let limit = if sodium_options::features::enabled("more_chat_history") {
            MAX_HISTORY_CAPACITY
        } else {
            DEFAULT_HISTORY_CAPACITY
        };
        chat.configure_history_capacity(limit);
    }
}
