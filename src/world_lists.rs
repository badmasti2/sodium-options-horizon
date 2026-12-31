use super::Game;
use horizon_client::{
    multiplayer::Screen as Servers,
    title::{self, Mode, Title, WorldEntry},
};
use sodium_options::{
    features::enabled,
    worlds::{self, Change},
};
use std::{
    fs, io,
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

pub fn request(game: &Game<'_>, next: &str) -> bool {
    let Some(t) = game.title.as_ref() else {
        return false;
    };
    match (&t.mode, next) {
        (
            Mode::Select {
                worlds, selected, ..
            },
            "world_delete",
        ) => {
            let Some(w) = selected.and_then(|i| worlds.get(i)) else {
                return true;
            };
            worlds::with(|s| s.ask(&format!("world:{}", w.folder), &w.name))
        }
        (
            Mode::Multiplayer(Servers::List {
                servers, selected, ..
            }),
            "server_delete",
        ) => {
            let Some(server) = selected.and_then(|i| servers.get(i)) else {
                return true;
            };
            worlds::with(|s| s.ask(&format!("server:{}", server.ip), &server.name))
        }
        _ => false,
    }
}
fn trash(saves: &Path) -> io::Result<PathBuf> {
    let path = saves
        .parent()
        .ok_or(io::ErrorKind::InvalidInput)?
        .join("world-trash");
    fs::create_dir_all(&path)?;
    if !fs::symlink_metadata(&path)?.is_dir()
        || path.canonicalize()?.parent() != saves.canonicalize()?.parent()
    {
        return Err(io::ErrorKind::InvalidInput.into());
    }
    Ok(path)
}
fn move_world(saves: &Path, known: &WorldEntry) -> horizon_client::Result<()> {
    let folder = &known.folder;
    if known.locked
        || !matches!(
            Path::new(folder)
                .components()
                .collect::<Vec<_>>()
                .as_slice(),
            [std::path::Component::Normal(_)]
        )
    {
        return Err("Invalid or locked world".into());
    }
    let source = saves.join(folder);
    if !fs::symlink_metadata(&source)?.is_dir()
        || source.canonicalize()?.parent() != Some(&saves.canonicalize()?)
        || !title::list_worlds(saves)
            .iter()
            .any(|w| !w.locked && w.is_same_save(known))
    {
        return Err("The selected world changed".into());
    }
    title::world_management::validate_world_folder(&source)?;
    let _session = horizon_client::save::SessionLock::acquire(&source)?;
    let destination = trash(saves)?.join(
        SystemTime::now()
            .duration_since(UNIX_EPOCH)?
            .as_millis()
            .to_string(),
    );
    fs::create_dir(&destination)?;
    // Only an atomic move. Never copy and delete, even on a cross-volume error.
    // Windows refuses to rename a directory while session.lock is open.
    // Check the lock right up to the rename and let Windows reject open files.
    #[cfg(windows)]
    drop(_session);
    if let Err(error) = fs::rename(&source, destination.join(folder)) {
        let _ = fs::remove_dir(&destination);
        return Err(error.into());
    }
    Ok(())
}
fn scroll(title: &mut Title, size: (f32, f32), filtered: &[usize]) -> f32 {
    if filtered.len() as f32 * 36. + 4. <= size.1.ceil() - 109. {
        return 0.;
    }
    let Mode::Select { selected, .. } = &title.mode else {
        return 0.;
    };
    let prior = *selected;
    // The title list owns its scroll offset. Ask its public row hit test where
    // the first visible row ends, and leave selection exactly as we found it.
    let mut hit = |y: f32| {
        if !title.select_world_at(size.0 * 0.5, y, size) {
            return None;
        }
        match &title.mode {
            Mode::Select { selected, .. } => *selected,
            _ => None,
        }
    };
    let first = hit(51.);
    let mut low = 0;
    let mut high = 36;
    while low + 1 < high {
        let mid = (low + high) / 2;
        if hit(51. + mid as f32) == first {
            low = mid;
        } else {
            high = mid;
        }
    }
    if let Mode::Select { selected, .. } = &mut title.mode {
        *selected = prior;
    }
    let row = filtered.iter().position(|i| Some(*i) == first).unwrap_or(0);
    (row * 36 + 36 - high) as f32
}

pub fn tick(game: &mut Game<'_>) {
    let Some(t) = game.title.as_ref() else { return };
    if !matches!(
        t.mode,
        Mode::Select { .. } | Mode::Multiplayer(Servers::List { .. })
    ) {
        return;
    }
    let (w, h) = game.gui_size();
    let Some(t) = game.title.as_mut() else { return };
    let mid = (w.ceil() / 2.).floor();
    let server = matches!(t.mode, Mode::Multiplayer(_));
    worlds::with(|state| {
        let change = state.take();
        if change.is_some() {
            game.audio.play_button_click();
        }
        match change {
            Some(Change::Pin(k)) if enabled("cherished") => {
                if state.pin(k).is_err() {
                    state.info("Could not save favorites.");
                }
            }
            Some(Change::Open) => {
                if let Ok(dir) = trash(&t.saves)
                    && horizon_client::desktop::open_path(&dir).is_ok()
                {
                } else {
                    state.info("Could not open the World Trash folder.");
                }
            }
            Some(Change::Move(k)) if !server && enabled("world_trash") && !state.pinned(&k) => {
                if let Mode::Select { worlds, .. } = &t.mode
                    && let Some(known) = worlds
                        .iter()
                        .find(|w| Some(w.folder.as_str()) == k.strip_prefix("world:"))
                {
                    match move_world(&t.saves, known) {
                        Ok(()) => {
                            t.worlds_changed();
                            t.open_by_id("world_select");
                            if enabled("trash_report") {
                                state.info("World moved to the Trash folder.");
                            }
                        }
                        Err(e) => {
                            eprintln!("World Trash: {e}");
                            state.info("Could not move this world. The original was kept.");
                        }
                    }
                }
            }
            _ => {}
        }
        state.start(&t.saves, server);
        if !enabled("cherished")
            || !enabled(if server {
                "star_servers"
            } else {
                "star_worlds"
            })
        {
            return;
        }
        match &mut t.mode {
            Mode::Select { worlds, selected } => {
                let key = |entry: &WorldEntry| {
                    (
                        !state.pinned(&format!("world:{}", entry.folder)),
                        std::cmp::Reverse(entry.modified),
                    )
                };
                if enabled("star_top") && !worlds.is_sorted_by_key(&key) {
                    let folder = selected
                        .and_then(|i| worlds.get(i))
                        .map(|w| w.folder.clone());
                    worlds.sort_by_cached_key(key);
                    *selected = folder.and_then(|id| worlds.iter().position(|w| w.folder == id));
                }
                let filter = t.search_text().to_lowercase();
                let Mode::Select { worlds, .. } = &t.mode else {
                    return;
                };
                let visible: Vec<_> = worlds
                    .iter()
                    .enumerate()
                    .filter(|(_, a)| {
                        filter.is_empty()
                            || a.name.to_lowercase().contains(&filter)
                            || a.folder.to_lowercase().contains(&filter)
                    })
                    .map(|(i, _)| i)
                    .collect();
                let offset = scroll(t, (w, h), &visible);
                let Mode::Select { worlds, .. } = &t.mode else {
                    return;
                };
                for (row, i) in visible.into_iter().enumerate() {
                    let y = 61. + 36. * row as f32 - offset;
                    if y > h - 76. {
                        break;
                    }
                    if y >= 49. {
                        state.row(format!("world:{}", worlds[i].folder), mid - 154., y);
                    }
                }
            }
            Mode::Multiplayer(Servers::List {
                servers,
                selected,
                scroll,
                held,
                ..
            }) => {
                if enabled("star_top")
                    && held.is_none()
                    && !servers.is_sorted_by_key(|s| !state.pinned(&format!("server:{}", s.ip)))
                {
                    let ip = selected.and_then(|i| servers.get(i)).map(|s| s.ip.clone());
                    servers.sort_by_cached_key(|s| !state.pinned(&format!("server:{}", s.ip)));
                    if let Some(id) = ip {
                        *selected = servers.iter().position(|s| s.ip == id);
                    }
                }
                for (row, s) in servers.iter().enumerate() {
                    let y = 45. + 36. * row as f32 - scroll.amount.trunc();
                    if y > h - 76. {
                        break;
                    }
                    if y >= 33. {
                        state.row(format!("server:{}", s.ip), (mid - 171.).max(0.), y);
                    }
                }
            }
            _ => {}
        }
    });
}
