//! Bind packet sender IDs to the retained chat lines without changing signed
//! or searchable text. Horizon decorates and wraps a line again on GUI resize.
use crate::features::{enabled, number, sender};
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::atomic::{AtomicBool, Ordering};

static BLOCKED: AtomicBool = AtomicBool::new(false);

pub fn active() -> bool {
    enabled("chat_heads") && !BLOCKED.load(Ordering::Relaxed)
}

pub(crate) fn set_pack_policy(blocked: bool) {
    BLOCKED.store(blocked, Ordering::Relaxed);
}

pub(crate) fn alias_line(text: &str) -> Option<(&str, &str)> {
    let (nick, real) = text.split_once(" is ")?;
    let nick = nick.trim_start_matches('~');
    for name in [nick, real] {
        if name.is_empty()
            || name.len() > 16
            || !name.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_')
        {
            return None;
        }
    }
    Some((nick, real))
}

// Scope aliases to the session. Do not let a nickname replace a connected account.
pub(crate) fn remember<'a>(nick: &str, real: &str, players: impl Iterator<Item = (&'a str, u128)>) {
    let mut profile = None;
    for (name, uuid) in players {
        if name.eq_ignore_ascii_case(nick) {
            SENDERS.with_borrow_mut(|s| s.aliases.remove(nick));
            return;
        }
        if uuid != 0 && name.eq_ignore_ascii_case(real) {
            profile = Some(uuid);
        }
    }
    if let Some(uuid) = profile {
        SENDERS.with_borrow_mut(|s| {
            if s.aliases.len() < 256 || s.aliases.contains_key(nick) {
                s.aliases.insert(nick.to_owned(), uuid);
            }
        });
    }
}

fn fingerprint(text: &str) -> u64 {
    let mut h = DefaultHasher::new();
    text.hash(&mut h);
    h.finish()
}

#[derive(Default)]
struct Senders {
    pending: Option<(u64, u128)>,
    ids: BTreeMap<u64, (u64, u128)>,
    first: Option<u64>,
    aliases: BTreeMap<String, u128>,
}

thread_local! {
    static SENDERS: RefCell<Senders> = RefCell::new(Senders::default());
}

pub(crate) fn received(line: Option<&str>, sender: u128) {
    SENDERS.with_borrow_mut(|s| {
        s.pending = line
            .filter(|_| sender != 0)
            .map(|text| (fingerprint(text), sender));
    });
}

pub(crate) fn clear() {
    SENDERS.with_borrow_mut(|s| *s = Senders::default());
}

impl Senders {
    fn lookup(&mut self, id: u64, text: &str) -> Option<u128> {
        let key = fingerprint(text);
        if let Some(entry) = self.pending.take().filter(|p| p.0 == key) {
            self.first.get_or_insert(id);
            self.ids.insert(id, entry);
            if self.ids.len() > 16384 {
                self.ids.pop_first();
            }
        }
        self.ids.get(&id).filter(|p| p.0 == key).map(|p| p.1)
    }
}

pub struct Face<'a> {
    pub uuid: Option<u128>,
    pub nickname: Option<&'a str>,
    pub name_start: usize,
}

pub fn face<'a>(id: u64, player: bool, original: &str, formatted: &'a str) -> Option<Face<'a>> {
    if !player && !enabled("head_system") {
        return None;
    }
    let mode = number("head_detection");
    let (uuid, server_uses_ids) = SENDERS.with_borrow_mut(|s| {
        let uuid = if player { s.lookup(id, original) } else { None };
        (
            uuid.filter(|_| mode != 2),
            s.first.is_some_and(|first| id >= first),
        )
    });
    if uuid.is_none() && (mode == 1 || (mode == 0 && server_uses_ids && enabled("head_smart"))) {
        return None;
    }
    let detected = sender(formatted);
    if detected.is_none() && uuid.is_none() {
        return None;
    }
    let uuid = uuid.or_else(|| {
        let (_, name) = detected?;
        if !enabled("head_aliases") {
            return None;
        }
        SENDERS.with_borrow(|s| s.aliases.get(name).copied())
    });
    Some(Face {
        uuid,
        nickname: detected.map(|(_, name)| name),
        name_start: detected.map_or(0, |(at, _)| at),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn alias_is_session_local_and_cannot_override_an_account() {
        clear();
        let roster = [("Alex", 123), ("Sam", 456)];
        assert!(alias_line("player is missing from the roster").is_none());
        assert!(alias_line("<Ghost> is Sam").is_none());
        let (nick, profile) = alias_line("~Ghost is Alex").unwrap();
        remember(nick, profile, roster.into_iter());
        remember("Sam", profile, roster.into_iter());
        remember("Unknown", "Outside", roster.into_iter());
        SENDERS.with_borrow(|s| {
            assert_eq!(s.aliases.len(), 1);
            assert_eq!(s.aliases[nick], 123);
        });
        clear();
        SENDERS.with_borrow(|s| assert!(s.aliases.is_empty()));
    }

    #[test]
    fn rewrap_preserves_packet_identity_without_attaching_to_replaced_lines() {
        let mut s = Senders::default();
        let line = "<~Alice> ok";
        s.pending = Some((fingerprint(line), 7));
        assert_eq!(s.lookup(1, line), Some(7));
        assert_eq!(s.lookup(1, line), Some(7));
        assert_eq!(s.lookup(2, line), None);
        assert_eq!(s.lookup(1, "Deleted message"), None);
        s.pending = Some((fingerprint("cancelled"), 8));
        assert_eq!(s.lookup(3, line), None);
        assert_eq!(s.lookup(4, "cancelled"), None);
    }
}
