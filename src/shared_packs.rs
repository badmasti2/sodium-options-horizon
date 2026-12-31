use super::Game;
use horizon_client::{
    datapack::DataPack,
    pack_screen::{PackInfo, Source, load_icon},
    packs::{self, Pack, Position},
    resource_source::ResourceSource,
};
use horizon_core::version::DATA_PACK_FORMAT;
use sodium_options::features::enabled;
use std::{path::PathBuf, sync::Arc};

fn folders() -> impl Iterator<Item = (&'static str, PathBuf)> {
    let root = std::env::var_os("HORIZON_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(Game::game_dir);
    let home = std::env::var_os("USERPROFILE").or_else(|| std::env::var_os("HOME"));
    [
        (enabled("simple_packs") && enabled("pack_shared"))
            .then(|| ("shared", root.join("datapacks"))),
        home.filter(|_| enabled("simple_packs") && enabled("download_packs"))
            .map(|p| ("downloads", PathBuf::from(p).join("Downloads"))),
    ]
    .into_iter()
    .flatten()
    .filter(|(_, p)| p.is_dir())
}
fn available() -> impl Iterator<Item = (Pack, ResourceSource)> {
    folders().flat_map(|(prefix, dir)| {
        // The world's strict loader logs every unrelated ZIP name in Downloads.
        // Horizon's pack browser quietly skips non-packs and validates directories.
        packs::folder(&dir, DATA_PACK_FORMAT)
            .into_iter()
            .filter_map(move |mut pack| {
                let base = pack.source.open().ok()?;
                // The browser chooses resource overlays. Use data overlays here.
                let bytes = base.read("pack.mcmeta").ok()?;
                let bytes = bytes.strip_prefix(b"\xef\xbb\xbf").unwrap_or(&bytes);
                let meta = serde_json::Deserializer::from_slice(bytes)
                    .into_iter::<serde_json::Value>()
                    .next()?
                    .ok()?;
                let overlays = packs::overlays_for(&meta, DATA_PACK_FORMAT).ok()?;
                let source = ResourceSource::overlaid(base, &overlays).ok()?;
                if source.namespaces("data").is_empty() {
                    return None;
                }
                // Keep external packs opt-in. Horizon auto-enables file/ entries.
                pack.id = format!("{prefix}/{}", pack.id.trim_start_matches("file/"));
                Some((pack, source))
            })
    })
}
pub fn add(mut original: Vec<Arc<DataPack>>) -> Vec<Arc<DataPack>> {
    original
        .extend(available().map(|(pack, source)| Arc::new(DataPack::from_source(pack.id, source))));
    original
}
pub fn list(mut original: Vec<PackInfo>) -> Vec<PackInfo> {
    let files = sodium_options::features::number("pack_files");
    // Filter only the picker. Existing selections can still resolve when a world is reopened.
    original.extend(
        available()
            .filter(|(p, _)| {
                let zip = matches!(&p.source, packs::Source::Zip(_));
                files == 0 || (files == 1) == zip
            })
            .map(|(mut pack, source)| {
                if enabled("pack_labels") {
                    let prefix = if pack.id.starts_with("shared/") {
                        "[Shared] "
                    } else {
                        "[Downloads] "
                    };
                    let mut title = horizon_client::text::Text::literal(prefix);
                    title.push(pack.title);
                    pack.title = title;
                }
                PackInfo {
                    icon: if enabled("pack_icons") {
                        source.read("pack.png").ok().as_deref().and_then(load_icon)
                    } else {
                        None
                    },
                    id: pack.id,
                    title: pack.title,
                    description: pack.raw_description,
                    description_style: pack.description_style,
                    source: Source::World,
                    compat: pack.compatibility,
                    required: false,
                    position: if sodium_options::features::number("pack_order") == 0 {
                        Position::Top
                    } else {
                        Position::Bottom
                    },
                    fixed: false,
                    hidden: false,
                }
            }),
    );
    original
}
