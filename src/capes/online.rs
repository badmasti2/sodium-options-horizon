//! The native adapter for Capes. Network responses are delivered on a later
//! client tick. No request is made when Capes is off or while watching a replay.
use super::config::{CapeConfig, CapeType};
use super::handler::{GameProfile, Uuid};
use crate::features::{enabled, number};
use mod_api::{ClientHost, HttpOutcome, HttpTicket};
use std::{cell::RefCell, collections::BTreeMap, time::Instant};

const PROVIDERS: [CapeType; 5] = [
    CapeType::Minecraft,
    CapeType::Optifine,
    CapeType::Labymod,
    CapeType::MinecraftCapes,
    CapeType::Cosmetica,
];
const LIMIT: usize = 64;
const FRAME_BYTES: usize = 64 * 64 * 4;
const FRAME_BUDGET: usize = 16 * 1024 * 1024;

fn config() -> Option<CapeConfig> {
    enabled("capes").then(|| CapeConfig {
        client_cape_type: PROVIDERS[number("cape_provider") as usize],
        enable_optifine: enabled("cape_optifine"),
        enable_labymod: enabled("cape_laby"),
        enable_minecraft_capes_mod: enabled("cape_mcm"),
        enable_cosmetica: enabled("cape_cosmetica"),
        enable_cloaks_plus: false,
        enable_elytra_texture: enabled("cape_elytra"),
    })
}

fn valid_name(name: &str) -> bool {
    (1..=16).contains(&name.len()) && name.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_')
}

struct Entry {
    profile: GameProfile,
    local: bool,
    next: usize,
    progress: Progress,
    texture: String,
    seen: bool,
    fresh: bool,
}

enum Progress {
    Pending,
    Image(String, bool),
    Waiting(HttpTicket, CapeType, Option<bool>),
    Decode(Vec<u8>, CapeType, bool),
    Loaded(Vec<Vec<u8>>, usize),
    Absent,
}

impl Entry {
    fn request(&mut self, cfg: &CapeConfig) -> Option<(CapeType, String, Option<bool>)> {
        if let Progress::Image(url, animated) = &self.progress {
            return Some((PROVIDERS[self.next - 1], url.clone(), Some(*animated)));
        }
        if !matches!(self.progress, Progress::Pending) {
            return None;
        }
        while self.next < PROVIDERS.len() {
            let i = self.next;
            self.next += 1;
            let kind = PROVIDERS[i];
            if self.local && cfg.client_cape_type != kind {
                continue;
            }
            if let Some(url) = kind.provider_url(&self.profile, cfg, self.local) {
                return Some((kind, url, None));
            }
        }
        self.progress = Progress::Absent;
        None
    }

    fn receive(&mut self, provider: CapeType, animated: Option<bool>, body: &[u8]) -> Progress {
        if body.is_empty() || body.len() > 1024 * 1024 {
            return Progress::Pending;
        }
        if let Some(animate) = animated.or(match provider {
            CapeType::Optifine | CapeType::Labymod => Some(false),
            _ => None,
        }) {
            let Some((w, h)) = png_size(body) else {
                return Progress::Pending;
            };
            // MinecraftCapes sends stacked PNG frames even on profiles
            // without the legacy animated_cape_url field.
            let strip = provider == CapeType::MinecraftCapes && h > w / 2;
            return Progress::Decode(body.to_vec(), provider, animate || strip);
        }
        texture_url(body, provider)
            .map_or(Progress::Pending, |(url, anim)| Progress::Image(url, anim))
    }
}

// Cape metadata is untrusted. A provider can point to its texture CDN, never
// to arbitrary hosts or the local network. Horizon additionally checks DNS.
fn texture_url(body: &[u8], kind: CapeType) -> Option<(String, bool)> {
    let v: serde_json::Value = serde_json::from_slice(body).ok()?;
    let (url, anim, domains) = match kind {
        CapeType::MinecraftCapes => {
            let animated = v
                .get("animated_cape_url")
                .and_then(|v| v.as_str())
                .filter(|s| !s.is_empty());
            (
                v.get("cape_url")
                    .and_then(|s| s.as_str())
                    .filter(|s| !s.is_empty())
                    .or(animated)?,
                animated.is_some(),
                &["minecraftcapes.net", "minecraftcapes.co.uk"][..],
            )
        }
        CapeType::Cosmetica => {
            let c = v.get("cloak")?;
            (
                c.get("texture")?.as_str()?,
                c.get("frames")
                    .and_then(|v| v.as_u64())
                    .is_some_and(|f| f > 1),
                &["cosmetica.cc", "textures.minecraft.net"][..],
            )
        }
        _ => return None,
    };
    if url.len() > 2048 || url.bytes().any(|b| !b.is_ascii_graphic() || b == b'\\') {
        return None;
    }
    let (host, _) = url.strip_prefix("https://")?.split_once('/')?;
    if !host
        .bytes()
        .all(|c| c.is_ascii_alphanumeric() || c == b'.' || c == b'-')
        || !domains
            .iter()
            .any(|x| host == *x || host.strip_suffix(*x).is_some_and(|s| s.ends_with('.')))
    {
        return None;
    }
    Some((url.to_owned(), anim))
}

fn png_size(data: &[u8]) -> Option<(u32, u32)> {
    if data.len() < 33 || !data.starts_with(b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR") {
        return None;
    }
    let w = u32::from_be_bytes(data[16..20].try_into().unwrap());
    let h = u32::from_be_bytes(data[20..24].try_into().unwrap());
    ((1..=2048).contains(&w) && (1..=2048).contains(&h)).then_some((w, h))
}

#[derive(Default)]
struct Cache {
    config: Option<CapeConfig>,
    players: BTreeMap<u128, Entry>,
    refresh: bool,
    animated: bool,
    base: Option<Instant>,
    frame: u64,
}

thread_local! { static CACHE:RefCell<Cache>=RefCell::default(); }

pub fn clear() {
    CACHE.set(Cache::default());
}
pub fn refresh() {
    CACHE.with_borrow_mut(|c| c.refresh = c.config.is_some());
}
pub fn tick(host: &mut dyn ClientHost) {
    if !enabled("capes") && !CACHE.with_borrow(|c| c.config.is_some()) {
        return;
    }
    let cfg = if host.local_player().is_some() && host.replay_state().is_none() {
        config()
    } else {
        None
    };
    CACHE.with_borrow_mut(|c| {
        if c.config != cfg {
            *c = Cache {
                config: cfg,
                refresh: true,
                ..Cache::default()
            };
        }
        let Some(cfg) = &c.config else { return };
        let pending = c
            .players
            .values()
            .filter(|p| matches!(p.progress, Progress::Waiting(..) | Progress::Decode(..)))
            .count();
        if pending >= 4 {
            return;
        }
        // Pace the provider lookups when joining crowded servers.
        for entry in c.players.values_mut() {
            if !matches!(entry.progress, Progress::Pending | Progress::Image(..)) {
                continue;
            }
            let restore = entry.next;
            let Some((provider, url, anim)) = entry.request(cfg) else {
                continue;
            };
            match host.http_get(&url, 0x43415045) {
                Ok(t) => entry.progress = Progress::Waiting(t, provider, anim),
                Err(mod_api::HttpRefusal::TooMany) => entry.next = restore,
                Err(_) => entry.progress = Progress::Absent,
            }
            break;
        }
    })
}
pub fn response(ticket: HttpTicket, outcome: &HttpOutcome) {
    if !enabled("capes") {
        return;
    }
    CACHE.with_borrow_mut(|c| {
        for p in c.players.values_mut() {
            if let Progress::Waiting(t, kind, anim) = p.progress
                && t == ticket
            {
                p.progress = match outcome {
                    HttpOutcome::Response { status: 200, body } => p.receive(kind, anim, body),
                    _ => Progress::Pending,
                };
                break;
            }
        }
    })
}

/// Invoked just after Horizon restores the account / server cape for every player.
pub fn begin_skin_pass() -> bool {
    CACHE.with_borrow_mut(|c| {
        if c.config.is_none() || !enabled("capes") {
            return false;
        }
        c.players.values_mut().for_each(|p| p.seen = false);
        true
    })
}

pub fn resolve(
    uuid: u128,
    name: &str,
    local: bool,
    elytra: bool,
    mut upload: impl FnMut(&str, &[u8], bool) -> bool,
) -> Option<String> {
    if !valid_name(name) || !local && (uuid >> 76) & 15 != 4 {
        return None;
    }
    CACHE.with_borrow_mut(|c| {
        let cfg = c.config.as_ref()?;
        if local && cfg.client_cape_type == CapeType::Minecraft {
            return None;
        }
        if !local && c.players.len() >= LIMIT && !c.players.contains_key(&uuid) {
            return None;
        }
        let entry = c.players.entry(uuid).or_insert_with(|| Entry {
            profile: GameProfile {
                id: Uuid(uuid, ((uuid >> 76) & 15) as u32),
                name: name.to_owned(),
                properties: vec![],
            },
            local,
            next: 1,
            progress: Progress::Pending,
            texture: format!("capes/sodium_options/{uuid:032x}"),
            seen: true,
            fresh: true,
        });
        entry.seen = true;
        if elytra && !cfg.enable_elytra_texture {
            return None;
        }
        if let Progress::Loaded(frames, index) = &entry.progress
            && upload(&entry.texture, &frames[*index], entry.fresh)
        {
            entry.fresh = false;
            return Some(entry.texture.clone());
        }
        None
    })
}
pub fn end_skin_pass() {
    CACHE.with_borrow_mut(|c| {
        c.players.retain(|_, p| p.seen);
        c.animated = c
            .players
            .values()
            .any(|p| matches!(&p.progress, Progress::Loaded(frames,_) if frames.len()>1));
    });
}

/// Decode through Horizon's PNG loader. Return whether the ordinary skin
/// pass must run. Advance animated textures at the original 100 ms interval.
pub fn frame(
    mut decode: impl FnMut(&[u8], bool, bool) -> Option<Vec<Vec<u8>>>,
    mut upload: impl FnMut(&str, &[u8]),
) -> bool {
    CACHE.with_borrow_mut(|c| {
        let mut refresh = std::mem::take(&mut c.refresh);
        if c.config.is_none() {
            return refresh;
        }
        if let Some(id) = c
            .players
            .iter()
            .find_map(|(id, p)| matches!(p.progress, Progress::Decode(..)).then_some(*id))
        {
            let live: usize = c
                .players
                .values()
                .map(|p| match &p.progress {
                    Progress::Loaded(frames, _) => frames.len() * FRAME_BYTES,
                    _ => 0,
                })
                .sum();
            let p = c.players.get_mut(&id).unwrap();
            if let Progress::Decode(bytes, kind, animated) = &p.progress
                && let Some(frames) = decode(bytes, *animated, *kind == CapeType::Labymod)
                && (1..=64).contains(&frames.len())
                && frames.iter().all(|v| v.len() == FRAME_BYTES)
                && live + frames.len() * FRAME_BYTES <= FRAME_BUDGET
            {
                c.animated |= frames.len() > 1;
                p.progress = Progress::Loaded(frames, 0);
                refresh = true;
            } else {
                p.progress = Progress::Pending;
            }
        }
        if c.animated {
            let frame = c
                .base
                .get_or_insert_with(Instant::now)
                .elapsed()
                .as_millis() as u64
                / 100;
            if frame != c.frame {
                c.frame = frame;
                for p in c.players.values_mut() {
                    if let Progress::Loaded(frames, i) = &mut p.progress
                        && frames.len() > 1
                    {
                        *i = frame as usize % frames.len();
                        upload(&p.texture, &frames[*i])
                    }
                }
            }
        }
        refresh
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn normalize_provider_metadata_and_reject_external_hosts() {
        let json = br#"{"cloak":{"texture":"https://cdn.cosmetica.cc/player/a.png","frames":4}}"#;
        let (url, anim) = texture_url(json, CapeType::Cosmetica).unwrap();
        assert!(anim && url.ends_with("a.png"));
        let json=br#"{"animated_cape_url":"https://api.minecraftcapes.net/animated/x","cape_url":"https://minecraftcapes.net/static/x"}"#;
        let (image, animated) = texture_url(json, CapeType::MinecraftCapes).unwrap();
        assert!(animated && image == "https://minecraftcapes.net/static/x");
        assert!(texture_url(br#"{"cape_url":"https://invalid.example/cape.png","animated_cape_url":"https://minecraftcapes.net/a.gif"}"#, CapeType::MinecraftCapes).is_none());
        for url in [
            "https://unrelated.invalid/x",
            "http://api.minecraftcapes.net/x",
            "https://badminecraftcapes.net/x",
            "https://minecraftcapes.net@different.invalid/x",
            "https://127.0.0.1/x",
        ] {
            let body = serde_json::json!({"cape_url":url}).to_string();
            assert_eq!(texture_url(body.as_bytes(), CapeType::MinecraftCapes), None);
        }
        assert!(!valid_name("../username"));
        assert!(valid_name("Local_007"));
    }
    #[test]
    fn regular_offline_looks_use_no_web_service() {
        let mut p = Entry {
            profile: GameProfile {
                id: Uuid(1, 0),
                name: "UnitTest".into(),
                properties: vec![],
            },
            local: true,
            next: 1,
            progress: Progress::Pending,
            texture: String::new(),
            seen: true,
            fresh: true,
        };
        assert!(p.request(&CapeConfig::default()).is_none());
        p.next = 1;
        p.progress = Progress::Pending;
        let cfg = CapeConfig {
            client_cape_type: CapeType::Labymod,
            ..CapeConfig::default()
        };
        assert_eq!(p.request(&cfg).unwrap().0, CapeType::Labymod);
        assert!(p.request(&cfg).is_none());
    }
    #[test]
    fn minecraftcapes_detects_stacked_png_even_when_the_animation_link_is_absent() {
        let mut data =
            include_bytes!("../../assets/sodium_options/textures/gui/sprites/armor.png").to_vec();
        let mut entry = Entry {
            profile: GameProfile {
                id: Uuid(1, 4),
                name: "Local".into(),
                properties: vec![],
            },
            local: true,
            next: 1,
            progress: Progress::Pending,
            texture: String::new(),
            seen: true,
            fresh: true,
        };
        // Simulate only the header in this stage, with no PNG allocations.
        data[16..20].copy_from_slice(&64_u32.to_be_bytes());
        for (height, animated) in [(32_u32, false), (64, true), (128, true)] {
            data[20..24].copy_from_slice(&height.to_be_bytes());
            let Progress::Decode(_, _, flag) =
                entry.receive(CapeType::MinecraftCapes, Some(false), &data)
            else {
                panic!()
            };
            assert_eq!(flag, animated);
            assert!(matches!(
                entry.receive(CapeType::Optifine, None, &data),
                Progress::Decode(_, _, false)
            ));
        }
    }
    #[test]
    fn invalid_oversized_or_truncated_lookups_never_reach_the_decoder() {
        let mut png =
            include_bytes!("../../assets/sodium_options/textures/gui/sprites/armor.png").to_vec();
        assert!(png_size(&png).is_some());
        assert!(png_size(&png[..20]).is_none());
        png[16] = 1;
        assert!(png_size(&png).is_none());
    }

    #[test]
    fn replies_do_not_cross_players_or_survive_a_reset() {
        clear();
        crate::features::update("capes", true);
        CACHE.with_borrow_mut(|c| {
            c.config = Some(CapeConfig {
                client_cape_type: CapeType::Optifine,
                ..CapeConfig::default()
            })
        });
        assert!(begin_skin_pass());
        assert!(resolve(31, "OnlyLocal", true, false, |_, _, _| true).is_none());
        assert!(resolve(11, "Other", false, false, |_, _, _| true).is_none()); // non-v4, remote
        CACHE.with_borrow_mut(|c| {
            assert_eq!(c.players.len(), 1);
            c.players.get_mut(&31).unwrap().progress =
                Progress::Waiting(HttpTicket(6), CapeType::Optifine, None);
        });
        let res = HttpOutcome::Response {
            status: 200,
            body: include_bytes!("../../assets/sodium_options/textures/gui/sprites/armor.png")
                .to_vec(),
        };
        response(HttpTicket(5), &res);
        assert!(!frame(|_, _, _| unreachable!(), |_, _| unreachable!()));
        response(HttpTicket(6), &res);
        assert!(frame(
            |_, a, l| {
                assert!(!a && !l);
                Some(vec![vec![7; FRAME_BYTES]])
            },
            |_, _| unreachable!()
        ));
        let id = resolve(31, "OnlyLocal", true, false, |_, b, fresh| {
            fresh && b.len() == FRAME_BYTES
        })
        .unwrap();
        assert!(id.starts_with("capes/sodium_options/"));
        assert!(resolve(31, "OnlyLocal", true, false, |_, _, fresh| !fresh).is_some());
        clear();
        response(HttpTicket(6), &res);
        assert!(!frame(|_, _, _| unreachable!(), |_, _| unreachable!()));
        crate::features::update("capes", false);
    }
}
