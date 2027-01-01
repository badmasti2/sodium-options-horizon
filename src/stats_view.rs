//! The live statistics stay owned by Horizon. Loaded files are only ever read here.
use super::{
    COLUMNS, CUSTOM, Format, Game, HudBatch, ItemStack, Text, format, item_rows, item_stat, ui,
};
use crate::game::mount_menu::__Fnr_Bridge___horizon_mixins_sodium_options_stat_mob as _;
use crate::game::stats::Stats;
use sodium_options::{
    features::{enabled, hud_abgr},
    statistics::{self, Action, View},
};
use std::{
    cell::RefCell,
    fs,
    io::{self, Read, Write},
    path::{Path, PathBuf},
    time::{Instant, SystemTime, UNIX_EPOCH},
};

const ITEMS: [&str; 6] = ["Mined", "Broken", "Crafted", "Used", "Picked up", "Dropped"];
const MOBS: [&str; 2] = ["Killed", "Killed by"];

struct Row {
    id: String,
    name: String,
    display: String,
    group: &'static str,
    value: i64,
    amounts: Vec<i32>,
}
#[derive(Default)]
struct Browser {
    file: Option<(PathBuf, Stats)>,
    rows: Vec<Row>,
    notice: String,
    refreshed: Option<Instant>,
    error: bool,
}
thread_local! { static BROWSER:RefCell<Browser>=RefCell::default(); }

fn read_file(p: &Path) -> io::Result<Stats> {
    let bad = || io::Error::from(io::ErrorKind::InvalidData);
    if !fs::symlink_metadata(p)?.is_file() {
        return Err(bad());
    }
    const LIMIT: u64 = 4 * 1024 * 1024;
    let mut bytes = Vec::new();
    fs::File::open(p)?.take(LIMIT + 1).read_to_end(&mut bytes)?;
    if bytes.len() as u64 > LIMIT {
        return Err(bad());
    }
    let json: serde_json::Value = serde_json::from_slice(&bytes).map_err(|_| bad())?;
    let mut total = 0;
    for (section, entries) in json["stats"].as_object().ok_or_else(bad)? {
        let map = entries.as_object().ok_or_else(bad)?;
        total += map.len();
        if total > 32_768
            || section.len() > 240
            || map.iter().any(|(id, v)| {
                id.len() > 240 || !v.as_i64().is_some_and(|n| i32::try_from(n).is_ok())
            })
        {
            return Err(bad());
        }
    }
    Ok(Stats::from_json(&json))
}
impl Browser {
    fn request(&mut self, game: &Game<'_>, action: Action, reverse: bool) -> io::Result<()> {
        let dir = std::env::var_os("HORIZON_HOME")
            .map(PathBuf::from)
            .unwrap_or_else(Game::game_dir)
            .join("stats_exports");
        fs::create_dir_all(&dir)?;
        self.notice.clear();
        match action {
            Action::Folder => {
                horizon_client::desktop::open_path(&dir)
                    .map_err(|_| io::Error::other("Could not open folder"))?;
            }
            Action::Save => {
                let id = SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .unwrap_or_default()
                    .as_millis();
                let mut out = fs::File::create_new(dir.join(format!("stats-{id}.json")))?;
                let stats = self.file.as_ref().map_or(&game.stats, |f| &f.1);
                out.write_all(stats.to_json().to_string().as_bytes())?;
                out.flush()?;
                self.notice = "Saved to stats_exports".into();
            }
            Action::Next => {
                let mut files = fs::read_dir(&dir)?
                    .filter_map(Result::ok)
                    .map(|f| f.path())
                    .filter(|p| p.extension().is_some_and(|x| x == "json"))
                    .collect::<Vec<_>>();
                files.sort();
                let i = self
                    .file
                    .as_ref()
                    .and_then(|f| files.iter().position(|p| p == &f.0))
                    .map_or(0, |n| n + 1);
                let mut next = i;
                for _ in 0..=files.len() {
                    next = (next + if reverse { files.len() } else { 1 }) % (files.len() + 1);
                    if next == 0 {
                        self.file = None;
                        break;
                    }
                    let path = &files[next - 1];
                    if let Ok(stats) = read_file(path) {
                        self.file = Some((path.clone(), stats));
                        break;
                    }
                    self.notice = "Skipped invalid statistics".into();
                }
                if files.is_empty() {
                    self.notice = "No saved statistics".into();
                }
                self.refreshed = None;
            }
            _ => {}
        }
        Ok(())
    }

    fn refresh(&mut self, g: &Game<'_>, v: &View) {
        let stats = self.file.as_ref().map_or(&g.stats, |f| &f.1);
        let query = v.search.to_lowercase();
        let mut rows = Vec::new();
        let mut put = |row: Row| {
            if (!v.active || row.value != 0)
                && (query.is_empty()
                    || row.name.to_lowercase().contains(&query)
                    || row.id.contains(&query)
                    || row.group.to_lowercase().contains(&query))
            {
                rows.push(row);
            }
        };
        if v.tab == 0 {
            for &(k, fmt) in CUSTOM {
                let id = format!("minecraft:{k}");
                let n = stats.get("custom", &id);
                let group = match fmt {
                    Format::Time => "Time",
                    Format::Distance => "Travel",
                    Format::Tenths => "Damage",
                    _ if k.contains("interact") || k.contains("open") => "Interactions",
                    _ => "General",
                };
                let name = Text::translate(&format!("stat.minecraft.{k}"), &[])
                    .plain()
                    .to_string();
                put(Row {
                    id,
                    name,
                    group,
                    value: i64::from(n),
                    display: format(fmt, n),
                    amounts: vec![],
                });
            }
        } else {
            let items = v.tab == 1;
            // Stored statistics are sparse. Only use the native nonzero list
            // for the active filter, not for an empty or freshly created world.
            let ids = if items && !v.active {
                g.res
                    .items()
                    .items
                    .keys()
                    .map(|key| &**key)
                    .filter(|key| *key != "minecraft:air")
                    .map(ToString::to_string)
                    .collect::<Vec<_>>()
            } else if items {
                item_rows(stats, |block| {
                    g.pack.assets.registry.default_state(block).map_or_else(
                        || "minecraft:air".into(),
                        |s| g.res.facts().get(s).item.to_string(),
                    )
                })
            } else {
                let mut set = std::collections::BTreeSet::new();
                for ty in ["minecraft:killed", "minecraft:killed_by"] {
                    set.extend(
                        stats
                            .type_map(ty)
                            .iter()
                            .filter(|(_, n)| **n > 0)
                            .map(|(id, _)| id.clone()),
                    );
                }
                if !v.active {
                    set.extend(g.res.mob_types().keys().cloned());
                }
                set.into_iter().collect()
            };
            let keys = if items { &ITEMS[..] } else { &MOBS[..] };
            for id in ids {
                let name = if items {
                    if g.res.items().get(&id).is_none() {
                        continue;
                    }
                    g.stack_hover_name(&ItemStack::new(&id, 1))
                } else {
                    Text::translate(&format!("entity.{}", id.replace(':', ".")), &[])
                        .plain()
                        .to_string()
                };
                let amounts: Vec<i32> = if items {
                    COLUMNS
                        .iter()
                        .map(|(ty, _)| {
                            item_stat(stats, ty, &id, |i| {
                                let state = g.res.items().get(i)?.block?;
                                Some(g.res.facts().get(state).name.to_string())
                            })
                            .unwrap_or(0)
                        })
                        .collect()
                } else {
                    vec![stats.get("killed", &id), stats.get("killed_by", &id)]
                };
                let best = (0..amounts.len()).max_by_key(|&i| amounts[i]).unwrap_or(0);
                let value = if v.metric == 0 {
                    amounts.iter().map(|&n| i64::from(n)).sum()
                } else {
                    i64::from(amounts[v.metric - 1])
                };
                let display = if !items && v.metric == 0 {
                    format!("{} / {}", amounts[0], amounts[1])
                } else {
                    value.to_string()
                };
                put(Row {
                    id,
                    name,
                    display,
                    group: if amounts[best] == 0 {
                        "Unused"
                    } else {
                        keys[best]
                    },
                    value,
                    amounts,
                });
            }
        }
        rows.sort_by(|a, b| {
            if v.grouped {
                a.group.cmp(b.group)
            } else {
                std::cmp::Ordering::Equal
            }
            .then_with(|| match v.sort {
                1 => b.value.cmp(&a.value),
                2 => a.value.cmp(&b.value),
                _ => std::cmp::Ordering::Equal,
            })
            .then_with(|| a.name.cmp(&b.name))
        });
        self.rows = rows;
        self.refreshed = Some(Instant::now());
    }
}

fn fitted(
    g: &Game<'_>,
    b: &mut HudBatch,
    label: &str,
    x: f32,
    y: f32,
    width: f32,
    color: u32,
    center: bool,
) {
    let atlas = &g.gui.atlas;
    let full = atlas.font.width(label);
    let scale = (width / full.max(1.)).min(1.);
    let x = if center {
        x + (width - full * scale) / 2.
    } else {
        x
    };
    let start = b.vertices.len();
    b.text(atlas, label, x.floor(), y, color, true);
    if scale < 1. {
        b.scale_since(start, x, y, scale, scale);
    }
}

pub fn draw(g: &mut Game<'_>, b: &mut HudBatch) {
    horizon_client::widgets::begin_screen(|| {
        horizon_client::widgets::ScreenInfo::new(
            "stats",
            Text::translate("gui.stats", &[]).plain().to_string(),
        )
    });
    let (w, h) = (b.width, b.height);
    if statistics::with(|v| std::mem::take(&mut v.click)) {
        g.audio.play_button_click();
    }
    let atlas = &g.gui.atlas;
    let (top, end) = (54., h - 33.);
    ui::menu_background(b, atlas, 0., 0., w, h, true);
    ui::separators(b, atlas, top, end, true);
    g.draw_screen_phase(b, horizon_client::screen_draw::RenderPhase::Background);
    let cursor = g.cursor.pixel();
    statistics::with(|v| {
        BROWSER.with_borrow_mut(|s| {
            if std::mem::take(&mut v.fresh) {
                *s = Browser::default();
            }
            if let Some((action, reverse)) = v.request.take() {
                s.error = s.request(g, action, reverse).is_err();
                if s.error {
                    s.notice = "Cannot access statistics".into();
                }
                if action == Action::Next {
                    v.offset = 0.;
                }
            }
            if std::mem::take(&mut v.changed)
                || s.refreshed.is_none()
                || (s.file.is_none()
                    && s.refreshed.is_some_and(|t| {
                        t.elapsed().as_secs()
                            >= sodium_options::features::number("stats_refresh") as u64
                    }))
            {
                s.refresh(g, v);
            }
            v.buttons.clear();
            v.done = [(w / 2. - 100.).floor(), h - 27., 200., 20.];
            let mut button = |act: Action, x: f32, y: f32, width: f32, label: &str, on: bool| {
                v.buttons.push(([x, y, width, 20.], act));
                let hover = ui::hovered(cursor, x, y, width, 20.);
                b.fill(
                    atlas,
                    x,
                    y,
                    width,
                    20.,
                    if hover {
                        hud_abgr(0xff567681)
                    } else if on {
                        hud_abgr(0xde265254)
                    } else {
                        hud_abgr(0xc60e1217)
                    },
                );
                if on {
                    b.fill(atlas, x, y + 18., width, 2., hud_abgr(0xff8ff3d6));
                }
                fitted(
                    g,
                    b,
                    label,
                    x + 3.,
                    y + 6.,
                    width - 6.,
                    if on { hud_abgr(0xffb5ffec) } else { 0xffeeeeee },
                    act != Action::Search,
                );
            };
            let tw = ((w - 99.) / 4.5).floor();
            for (i, label) in ["General", "Items", "Mobs"].iter().enumerate() {
                button(
                    Action::Tab(i),
                    5. + i as f32 * tw,
                    4.,
                    tw - 2.,
                    label,
                    v.tab == i,
                );
            }
            let file = s
                .file
                .as_ref()
                .and_then(|(p, _)| p.file_stem()?.to_str())
                .unwrap_or("Current");
            button(
                Action::Next,
                5. + tw * 3.,
                4.,
                w - tw * 3. - 98.,
                &format!("{file} >"),
                s.file.is_some(),
            );
            button(Action::Save, w - 91., 4., 40., "Save", false);
            button(Action::Folder, w - 49., 4., 44., "Folder", false);
            let sw = (w * 0.32).floor();
            let mut text = if v.focused {
                format!("{}_", v.search)
            } else if v.search.is_empty() {
                "Search statistics...".into()
            } else {
                v.search.clone()
            };
            while atlas.font.width(&text) > sw - 9. && !text.is_empty() {
                text.remove(0);
            }
            button(Action::Search, 5., 28., sw - 2., &text, v.focused);
            let cw = ((w - 8. - sw) / if v.tab == 0 { 3. } else { 4. }).floor();
            let x = sw + 5.;
            button(
                Action::Sort,
                x,
                28.,
                cw - 2.,
                ["A - Z", "Highest", "Lowest"][v.sort],
                v.sort != 0,
            );
            button(
                Action::Active,
                x + cw,
                28.,
                cw - 2.,
                if v.active { "Nonzero" } else { "All values" },
                v.active,
            );
            button(Action::Group, x + cw * 2., 28., cw - 2., "Group", v.grouped);
            if v.tab != 0 {
                let label = match (v.tab, v.metric) {
                    (1, 0) => "Total",
                    (1, m) => ITEMS[m - 1],
                    (_, 0) => "Kills / deaths",
                    (_, m) => MOBS[m - 1],
                };
                button(
                    Action::Metric,
                    x + cw * 3.,
                    28.,
                    cw - 2.,
                    label,
                    v.metric != 0,
                );
            }
            let stride = if v.tab == 0 {
                17.
            } else if v.tab == 1 {
                36.
            } else {
                49.
            } + if v.grouped { 10. } else { 0. };
            let cols = if v.tab == 0 {
                1
            } else {
                ((w - 18.) / 105.).floor().max(1.) as usize
            };
            let visible = ((end - top - 6.) / stride).floor().max(1.) as usize;
            let lines = s.rows.len().div_ceil(cols);
            v.max = lines.saturating_sub(visible) as f32;
            v.offset = v.offset.clamp(0., v.max);
            v.bar = if v.max > 0. {
                [w - 10., top, 10., end - top]
            } else {
                [0.; 4]
            };
            let first = v.offset.round() as usize * cols;
            let rw = (w - 18.) / cols as f32;
            let mut tip = None;
            for (i, row) in s.rows.iter().skip(first).take(cols * visible).enumerate() {
                let x = 6. + (i % cols) as f32 * rw;
                let y = top + 3. + (i / cols) as f32 * stride;
                let hover = ui::hovered(cursor, x, y, rw - 2., stride - 2.);
                b.fill(
                    atlas,
                    x,
                    y,
                    rw - 2.,
                    stride - 2.,
                    if hover { hud_abgr(0xbf324453) } else { hud_abgr(0x9e0a1018) },
                );
                if v.grouped {
                    b.text(atlas, row.group, x + 4., y + stride - 12., hud_abgr(0xff96a5b8), true);
                }
                if v.tab == 0 {
                    let amount = atlas.font.width(&row.display);
                    fitted(
                        g,
                        b,
                        &row.name,
                        x + 5.,
                        y + 4.,
                        rw - amount - 16.,
                        0xfff1f1f1,
                        false,
                    );
                    b.text(
                        atlas,
                        &row.display,
                        x + rw - amount - 7.,
                        y + 4.,
                        hud_abgr(0xffa9eed1),
                        true,
                    );
                } else {
                    let margin = if v.tab == 1 {
                        g.draw_item(b, &ItemStack::new(&row.id, 1), x + 6., y + 9.);
                        27.
                    } else if enabled("stat_models")
                        && let Some(kind) = g.res.mob_types().get(&row.id)
                    {
                        let size =
                            (31. / (kind.height as f32).max(kind.width as f32).max(1.)).min(20.);
                        let mob = horizon_client::mobs::Mob::new(
                            0,
                            kind.clone(),
                            horizon_core::geometry::Vec3::new(0., 0., 0.),
                            0.,
                        );
                        g.__horizon_mixins_sodium_options_stat_mob(
                            b,
                            &mob,
                            x,
                            y,
                            x + 38.,
                            y + 45.,
                            size,
                            0.,
                        );
                        39.
                    } else {
                        5.
                    };
                    let y = y + if v.tab == 1 { 7. } else { 13. };
                    fitted(
                        g,
                        b,
                        &row.name,
                        x + margin,
                        y,
                        rw - margin - 5.,
                        0xffffffff,
                        false,
                    );
                    fitted(
                        g,
                        b,
                        &row.display,
                        x + margin,
                        y + 12.,
                        rw - margin - 5.,
                        hud_abgr(0xffa9eed1),
                        false,
                    );
                    if hover {
                        tip = Some(row);
                    }
                }
            }
            if s.rows.is_empty() {
                fitted(
                    g,
                    b,
                    "No matching statistics",
                    6.,
                    (top + end) * 0.5,
                    w - 12.,
                    0xffcccccc,
                    true,
                );
            }
            if v.max > 0. {
                let step = (end - top) / visible as f32;
                ui::scrollbar(
                    b,
                    atlas,
                    w - 8.,
                    top,
                    end,
                    step * lines as f32,
                    step * v.offset,
                );
            }
            let side = w / 2. - 110.;
            fitted(
                g,
                b,
                &format!("{} {}", s.rows.len(), if s.rows.len() == 1 { "entry" } else { "entries" }),
                5.,
                h - 21.,
                side,
                hud_abgr(0xffb1b8bf),
                true,
            );
            fitted(
                g,
                b,
                &s.notice,
                w * 0.5 + 105.,
                h - 21.,
                side,
                if s.error { hud_abgr(0xffff8075) } else { hud_abgr(0xffa9eed1) },
                true,
            );
            g.draw_stats_footer(b, w, h);
            if enabled("stats_tips")
                && let Some(row) = tip
            {
                let mut lines = vec![Text::literal(row.name.clone())];
                let keys = if v.tab == 1 { &ITEMS[..] } else { &MOBS[..] };
                for (label, n) in keys.iter().zip(&row.amounts) {
                    lines.push(Text::literal(format!(
                        "{label}: {}",
                        format(Format::Default, *n)
                    )));
                }
                ui::tooltip(b, atlas, &lines, cursor);
            }
        })
    });
    g.draw_screen_phase(b, horizon_client::screen_draw::RenderPhase::Foreground);
}
