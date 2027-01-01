//! Live, independently positioned BetterF3 columns. Query Horizon's existing diagnostics
//! only while F3 is visible. Server-restricted views never collect location or target data.
use super::{Game, HeightmapType, ServerDebug, overlay};
use horizon_client::{
    hud::HudBatch,
    hud_layout::{self, GuiDraw, PoseOp},
    text::Text,
};
use sodium_options::{
    better_f3::{self as bf, DISABLED, MODULES, Module},
    features::{enabled, number},
};
use std::{
    cell::RefCell,
    sync::OnceLock,
    time::{Duration, Instant},
};

#[derive(Default)]
struct State {
    open: bool,
    offset: i32,
    animated: Option<Instant>,
    synced: Option<Instant>,
    metrics: Option<(Instant, overlay::ProcessMemory, i64)>,
    rows: [Vec<Option<Text>>; 2],
    reduced: bool,
}
thread_local! {static STATE: RefCell<State> = RefCell::new(State::default());}
static CPU: OnceLock<String> = OnceLock::new();

// Capture only the two extra fields while Horizon already has the local server's debug request.
#[derive(Clone, Copy)]
struct Sample {
    at: (super::Dim, [i32; 3]),
    light: u8,
    slime: bool,
}
static SAMPLE: std::sync::Mutex<Option<Sample>> = std::sync::Mutex::new(None);
pub(super) fn sample_server(game: &Game<'_>, feet: [i32; 3]) {
    use horizon_core::random::{RandomSource, slime_chunk_random};
    let [x, y, z] = feet;
    let sample = (game.world.loaded(x, z)
        && (game.world.bottom_y()..game.world.top_y()).contains(&y))
    .then(|| Sample {
        at: (game.dim, feet),
        light: game.world.light(x, y, z),
        slime: slime_chunk_random(x >> 4, z >> 4, game.level.seed, 987_234_911)
            .next_int_bound(10)
            .unwrap_or(1)
            == 0,
    });
    *SAMPLE.lock().unwrap_or_else(|e| e.into_inner()) = sample;
}

fn span(value: impl ToString, color: u32) -> Text {
    Text::literal(value.to_string()).with_color(color)
}
fn label(name: &str, value: impl ToString, colors: [u32; 5]) -> Text {
    let mut line = span(format!("{name}: "), colors[0]);
    line.push(span(value, colors[1]));
    line
}
fn title_case(name: &str) -> String {
    let mut it = name.chars();
    it.next().map_or(String::new(), |c| {
        format!("{}{}", c.to_ascii_uppercase(), it.as_str())
    })
}
fn themed(mut m: Module) -> Module {
    if m.id == 1 {
        return m;
    }
    let colors = match number("debug_colors") {
        1 => [0xffaccc, 0xa6e3ff],
        2 => [0xff9158, 0xffefbf],
        3 => [0x5fe3b5, 0xbdffbe],
        4 => [0xdadada, 0xcccccc],
        _ => return m,
    };
    m.colors[..2].copy_from_slice(&colors);
    m
}
impl State {
    fn advance(&mut self, open: bool, now: Instant) -> bool {
        if !open && !self.open && self.animated.is_none() {
            return false;
        }
        if self.open != open {
            if open && self.animated.is_none() {
                self.offset = 200;
            }
            self.open = open;
            self.animated = Some(now);
            self.synced = None;
        }
        let Some(last) = self.animated else {
            return open;
        };
        if !enabled("debug_animate") {
            self.offset = 0;
            self.animated = None;
            return open;
        }
        let ticks = (now.duration_since(last).as_millis() / 10).min(40);
        let speed = number("debug_speed") as f32 / 100.;
        for _ in 0..ticks {
            let step = (100 + self.offset) / 10 - 9;
            self.offset = if open {
                ((self.offset as f32 / speed) as i32 - step).max(0)
            } else {
                ((self.offset + step) as f32 * speed) as i32
            };
            if (open && self.offset == 0) || (!open && self.offset >= 300) {
                self.animated = None;
                return open;
            }
        }
        self.animated = Some(last + Duration::from_millis(ticks as u64 * 10));
        true
    }
}

pub(crate) fn better_f3_join(game: &mut Game<'_>) {
    thread_local! {
        static SESSION:std::cell::Cell<(bool,bool)>=const{std::cell::Cell::new((false,false))};
    }
    let (joined, was_open) = SESSION.get();
    if game.title.is_some() || game.player.is_none() {
        if joined {
            STATE.with_borrow_mut(|s| *s = State::default());
            SESSION.set((false, false));
            *SAMPLE.lock().unwrap_or_else(|e| e.into_inner()) = None;
        }
        return;
    }
    if !joined && enabled("debug_auto") {
        game.set_debug_overlay(true);
    }
    if game.debug && !was_open {
        let charts = &mut game.debug_charts;
        if enabled("debug_profiler") && !charts.profiler.shown {
            charts.profiler.toggle(&mut game.debug);
        }
        if enabled("debug_tps") && !charts.fps {
            charts.toggle_fps(&mut game.debug);
        }
        if enabled("debug_ping") && !charts.network && !enabled("debug_tps") {
            charts.toggle_network(&mut game.debug);
        }
    }
    SESSION.set((true, game.debug));
}
pub(crate) fn draw_better_f3(game: &Game<'_>, batch: &mut HudBatch, size: [u32; 2]) -> bool {
    if game.title.is_some() || game.screen == crate::game::Screen::DebugOptions || game.ui.hide_gui
    {
        return false;
    }
    if !matches!(
        game.screen,
        crate::game::Screen::Playing | crate::game::Screen::Chat
    ) {
        return game.debug;
    }
    STATE.with_borrow_mut(|state| {
        let now = Instant::now();
        if !state.advance(game.debug, now) {
            return false;
        }
        let reduced = game.reduced_debug_info();
        let (scale, [width, height]) = overlay::scale(
            size.map(|n| n as i32),
            batch.scale as i32,
            game.settings.file.int("debugGuiScale"),
            game.settings.force_unicode,
            [batch.width as i32, batch.height as i32],
        );
        let mut text_scale = number("debug_scale") as f32 / 100.;
        let inset = number("debug_margin");
        let swap = !enabled("debug_sides");
        let alpha = number("debug_alpha");
        let bg = ((alpha as u32) << 24)
            | ((number("debug_bg_r") as u32) << 16)
            | ((number("debug_bg_g") as u32) << 8)
            | number("debug_bg_b") as u32;
        let shadow = enabled("debug_shadow");
        if state.reduced != reduced
            || state
                .synced
                .is_none_or(|t| now.duration_since(t) >= Duration::from_millis(50))
            || !enabled("debug_cache")
        {
            state.reduced = reduced;
            state.synced = Some(now);
            let layout = bf::layout();
            let needs = |id| {
                layout
                    .0
                    .iter()
                    .flatten()
                    .any(|m| m.id == id && m.hidden & DISABLED == 0)
            };
            let server = game.server_debug(!reduced && (needs(5) || needs(6) || needs(7)), false);
            if needs(12)
                && state
                    .metrics
                    .as_ref()
                    .is_none_or(|(at, _, _)| now.duration_since(*at) >= Duration::from_millis(500))
                && let Some(mem) = overlay::ProcessMemory::read()
            {
                let rate = state.metrics.map_or(0, |(t, prev, _)| {
                    ((mem.allocated as i64 - prev.allocated as i64) as f64
                        / now.duration_since(t).as_secs_f64()) as i64
                });
                state.metrics = Some((now, mem, rate));
            }
            for (side, mods) in layout.0.iter().enumerate() {
                let rows = &mut state.rows[side];
                rows.clear();
                for &m in mods {
                    if m.hidden & DISABLED != 0 {
                        continue;
                    }
                    if m.id == 10 {
                        rows.extend(std::iter::repeat_n(None, m.spaces()));
                        continue;
                    }
                    let n = rows.len();
                    better_module(
                        game,
                        themed(m),
                        rows,
                        server.as_ref(),
                        state.metrics,
                        size,
                        reduced,
                    );
                    if rows.len() > n {
                        if enabled("debug_spaces") {
                            rows.push(None);
                        }
                        if number("debug_gap") > 0 {
                            rows.push(Some(Text::literal("")));
                        }
                    }
                }
            }
        }
        // Chat and toast coordinates are in HUD units. F3 can use a different scale.
        let chat_top = crate::game::ui_motion::chat_top().unwrap_or(batch.height);
        let slots = game.toast_slots_used();
        let toast_bottom = slots.checked_ilog2().map_or(0, |i| (i + 1) * 32) as f32;
        let [left, right] = crate::game::ui_motion::top_corners(game);
        let left_top = (left / scale).ceil() as i32;
        let right_top = ((if enabled("fancy_toasts") && toast_bottom > 0. {
            right + toast_bottom
        } else {
            right.max(toast_bottom)
        }) / scale).ceil() as i32;
        let left_bottom = if chat_top < batch.height {
            ((chat_top - 2.) / scale).floor() as i32
        } else {
            height
        };
        let gap = number("debug_gap");
        let atlas = &game.gui.atlas;
        // Account for both axes even when there is no chat or toast. Otherwise
        // the last line disappears and long device names can cover the left column.
        let mut columns = [[0; 2]; 2];
        for (side, rows) in state.rows.iter().enumerate() {
            if rows.is_empty() {
                continue;
            }
            let right = (side != 0) ^ swap;
            let mut needed = 2 * inset;
            let mut widest = 0;
            for row in rows {
                let length = row.as_ref().map(|t| atlas.font.width_text(t) as i32);
                widest = widest.max(length.unwrap_or_default());
                needed += if gap > 0 && length == Some(0) { gap } else { 9 };
            }
            columns[right as usize] = [widest + inset + 1, needed];
        }
        text_scale = bf::fitting_scale(
            text_scale,
            batch.scale as f32 * scale,
            width,
            [left_bottom - left_top, height - right_top],
            columns,
        );
        let text_width = (width as f32 / text_scale) as i32;
        let mut draws = vec![GuiDraw::Push(vec![PoseOp::Scale(
            scale * text_scale,
            scale * text_scale,
        )])];
        for (side, rows) in state.rows.iter().enumerate() {
            let right = (side != 0) ^ swap;
            let top = if right { right_top } else { left_top };
            let mut y = inset + (top as f32 / text_scale).ceil() as i32;
            let bottom = if right { height } else { left_bottom };
            for row in rows {
                if (y + 8) as f32 * text_scale > bottom as f32 {
                    break;
                }
                if let Some(text) = row {
                    let w = atlas.font.width_text(text) as i32;
                    if w == 0 {
                        y += gap;
                        continue;
                    }
                    let x = if right {
                        text_width - inset - w + state.offset
                    } else {
                        inset - state.offset
                    };
                    if bg >> 24 != 0 && w > 0 {
                        draws.push(GuiDraw::Fill {
                            x0: x - 1,
                            x1: x + w + 1,
                            y0: y - 1,
                            y1: y + 8,
                            color: bg,
                        });
                    }
                    draws.push(GuiDraw::Text {
                        text: text.clone(),
                        x,
                        y,
                        color: 0xffe0e0e0,
                        shadow,
                    });
                    y += 9;
                } else {
                    y += 9;
                }
            }
        }
        draws.push(GuiDraw::Pop);
        if game.debug {
            draws.push(GuiDraw::Push(vec![PoseOp::Scale(scale, scale)]));
            draws.extend(game.debug_charts.draw(
                &atlas.font,
                width,
                height,
                game.settings.max_fps,
                1000.0 / game.clock.rate(),
                !game.has_singleplayer_server(),
            ));
            draws.push(GuiDraw::Pop);
        }
        hud_layout::paint(batch, atlas, &draws);
        true
    })
}

fn better_module(
    game: &Game<'_>,
    m: Module,
    rows: &mut Vec<Option<Text>>,
    server: Option<&ServerDebug>,
    metrics: Option<(Instant, overlay::ProcessMemory, i64)>,
    size: [u32; 2],
    reduced: bool,
) {
    let colors = m.colors;
    let names = MODULES[m.id].1;
    let [k, v, a, b, c] = colors;
    let ok = |i| {
        m.visible(i)
            && (!reduced
                || match m.id {
                    0 | 1 | 3 | 9 | 12 | 13 => true,
                    2 => matches!(i, 0 | 3),
                    4 => i == 2,
                    5 => matches!(i, 0 | 2..=5),
                    7 => i < 2,
                    _ => false,
                })
    };
    if reduced && !matches!(m.id, 0..=5 | 7 | 9 | 12 | 13) {
        return;
    }
    macro_rules! line {
        ($i:expr,$text:expr) => {
            if ok($i) {
                rows.push(Some($text));
            }
        };
    }
    macro_rules! pair {
        ($i:expr,$value:expr) => {
            line!($i, label(names[$i], $value, colors))
        };
    }
    let settings = &game.settings;
    match m.id {
        0 => {
            let mut name = span("Minecraft ", k);
            name.push(span(
                format!("{} (Horizon)", horizon_client::save::VERSION_NAME),
                v,
            ));
            line!(0, name);
        }
        1 => {
            let fps = game.fps.round() as i32;
            let max = if settings.max_fps >= 260 || settings.max_fps == 0 {
                "Unlimited".into()
            } else {
                settings.max_fps.to_string()
            };
            let vsync = if settings.vsync { " with V-Sync" } else { "" };
            line!(
                0,
                span(
                    format!("{fps} fps / {max} fps{vsync}"),
                    if fps >= 60 {
                        k
                    } else if fps >= 20 {
                        v
                    } else {
                        a
                    }
                )
            );
        }
        2 => {
            pair!(0, settings.render_distance);
            pair!(1, title_case(&settings.graphics_preset));
            pair!(
                2,
                match settings.clouds.as_str() {
                    "true" => "Fancy",
                    "fast" => "Fast",
                    "false" => "Off",
                    x => x,
                }
            );
            pair!(3, settings.biome_blend);
            if !settings.horizon.shader_pack.is_empty() {
                pair!(4, &settings.horizon.shader_pack);
            }
        }
        3 => {
            if let Some(local) = &game.integrated {
                let ms = local.smoothed_tick_ms();
                line!(0, span(format!("Integrated Server at {ms:.0} ms ticks"), k));
            } else if let Some(remote) = &game.remote {
                line!(0, span(&remote.brand, k));
            }
            let [tx, rx] = game.debug_charts.packet_rates;
            pair!(1, tx.round() as i64);
            pair!(2, rx.round() as i64);
            pair!(
                3,
                if game.clock.sprinting() {
                    "sprinting"
                } else if game.clock.stepping() {
                    "frozen - stepping"
                } else if game.clock.frozen() {
                    "frozen"
                } else {
                    "running"
                }
            );
        }
        4 => {
            let Some(p) = game.player.as_ref().map(|p| p.position) else {
                return;
            };
            let coords = [p.x, p.y, p.z];
            let pos = coords.map(|n| n.floor() as i32);
            let xyz = |i: usize, parts: [String; 3]| {
                let mut text = if i == 0 {
                    let mut t = span("X", a);
                    t.push(span("Y", b));
                    t.push(span("Z", c));
                    t.push(span(": ", k));
                    t
                } else {
                    span(format!("{}: ", names[i]), k)
                };
                for (n, (part, color)) in parts.into_iter().zip([a, b, c]).enumerate() {
                    if n > 0 {
                        text.push(span("  ", k));
                    }
                    text.push(span(part, color));
                }
                text
            };
            line!(
                0,
                xyz(
                    0,
                    [
                        format!("{:.3}", p.x),
                        format!("{:.5}", p.y),
                        format!("{:.3}", p.z)
                    ]
                )
            );
            line!(1, xyz(1, pos.map(|n| n.to_string())));
            line!(2, xyz(2, pos.map(|n| (n & 15).to_string())));
            line!(3, xyz(3, pos.map(|n| (n >> 4).to_string())));
            if !reduced {
                let vel = game.known_player_movement().scale(20.0);
                line!(4, xyz(4, [vel.x, vel.y, vel.z].map(|n| format!("{n:.3}"))));
                pair!(5, format!("{:.3}", vel.length()));
                pair!(6, format!("{:.3}", vel.x.hypot(vel.z)));
            }
        }
        5 => {
            if let Some(renderer) = &game.renderer {
                let side = (2 * settings.render_distance + 1) as usize;
                let mut line = span("Chunk Sections rendered", k);
                line.push(span("/total: ", a));
                line.push(span(renderer.drawn_sections, v));
                line.push(span(
                    format!(
                        "/{}",
                        side * side * (game.world.layout().height() / 16) as usize
                    ),
                    a,
                ));
                line!(0, line);
            }
            let active = sodium_options::features::cave_visibility();
            line!(
                1,
                label(
                    names[1],
                    if active { "Enabled" } else { "Disabled" },
                    [k, if active { b } else { c }, 0, 0, 0]
                )
            );
            pair!(2, game.streaming.pending());
            pair!(3, game.pending_uploads.len());
            let range = game
                .remote
                .as_ref()
                .map_or(settings.render_distance, |r| r.view_distance);
            // Horizon's native mesher has no Java chunk builder buffer pool.
            pair!(4, "N/A");
            pair!(5, (2 * (range.max(2) + 3) + 1).pow(2));
            pair!(6, game.world.chunks.len());
            if let Some((n, _)) = server.and_then(|s| s.chunks.as_ref()) {
                pair!(7, n);
            }
            pair!(8, game.streaming.forced.len());
            if let Some((n, _)) = server.and_then(|s| s.spawn_counts) {
                pair!(9, n);
            }
            if !reduced && let Some([x, _, z]) = game.debug_feet() {
                pair!(10, format!("r.{}.{}.mca", x >> 9, z >> 9));
            }
        }
        6 => {
            let Some([x, y, z]) = game.debug_feet() else {
                return;
            };
            pair!(0, game.dim.id());
            let dir = [
                "South (Towards positive Z)",
                "West (Towards negative X)",
                "North (Towards negative Z)",
                "East (Towards positive X)",
            ];
            pair!(1, dir[((game.yaw / 90. + 0.5).floor() as i32 & 3) as usize]);
            let yaw = (game.yaw + 180.).rem_euclid(360.) - 180.;
            pair!(2, format!("Yaw: {yaw:.1}  Pitch: {:.1}", game.pitch));
            let sample = server.and_then(|s| {
                let at = s.at?;
                SAMPLE
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .filter(|v| v.at == at && v.at.0 == game.dim && v.at.1 == [x, y, z])
            });
            if game.world.loaded(x, z) {
                let light = game.world.light(x, y, z);
                let (sky, block) = (light >> 4, light & 15);
                pair!(
                    3,
                    format!("Total: {}  Sky: {sky}  Block: {block}", sky.max(block))
                );
                if let Some(Sample { light, .. }) = sample {
                    pair!(4, format!("Sky: {}  Block: {}", light >> 4, light & 15));
                }
                pair!(
                    5,
                    format!(
                        "WS: {}  MB: {}",
                        game.column_height(HeightmapType::WorldSurface, x, z) - 1,
                        game.column_height(HeightmapType::MotionBlocking, x, z) - 1
                    )
                );
                if let Some(h) = server.and_then(|s| s.heights) {
                    pair!(
                        6,
                        format!(
                            "WS: {}  OF: {}  MB: {}  ML: {}",
                            h[0] - 1,
                            h[1] - 1,
                            h[2] - 1,
                            h[3] - 1
                        )
                    );
                }
            }
            if y >= game.world.bottom_y()
                && y < game.world.top_y()
                && let Some(chunk) = game.world.chunks.get(&(x >> 4, z >> 4))
                && let Some(biome) = game.res.biomes().list.get(chunk.biome(x, y, z) as usize)
            {
                pair!(7, &biome.name);
            }
            if let Some(diff) = server.and_then(|s| s.difficulty) {
                pair!(
                    8,
                    format!(
                        "{diff:.2}  Clamped: {:.2}",
                        ((diff - 2.) * 0.5).clamp(0., 1.)
                    )
                );
            }
            pair!(9, game.world.day_time.rem_euclid(24000));
            pair!(10, game.world.day_time.div_euclid(24000));
            if let Some(sample) = sample {
                pair!(11, sample.slime);
            } else {
                pair!(11, "unknown");
            }
        }
        7 => {
            pair!(0, game.particles.len());
            if ok(1) {
                let mut t = span("Entities rendered", k);
                t.push(span("/total: ", a));
                t.push(span(game.rendered_mobs.get(), v));
                t.push(span(format!("/{}", game.debug_entity_count()), a));
                rows.push(Some(t));
            }
            if let Some((_, counts)) = server.and_then(|s| s.spawn_counts) {
                for (i, n) in counts.into_iter().enumerate() {
                    pair!(i + 2, n);
                }
            }
        }
        8 => {
            let used = game.audio.engine.used_channels();
            let max = [
                horizon_client::sound_engine::STATIC_CHANNELS,
                horizon_client::sound_engine::STREAMING_CHANNELS,
            ];
            for i in 0..2 {
                if !ok(i) {
                    continue;
                }
                let mut t = span(format!("{} playing", names[i]), k);
                t.push(span("/maximum: ", a));
                t.push(span(used[i], v));
                t.push(span(format!("/{}", max[i]), a));
                rows.push(Some(t));
            }
            pair!(2, format!("{:.0}%", game.ambience.moodiness * 100.));
        }
        9 => {
            for (i, show) in [
                game.debug_charts.profiler.shown,
                game.debug_charts.fps,
                game.debug_charts.network,
            ]
            .into_iter()
            .enumerate()
            {
                line!(
                    i,
                    label(
                        names[i],
                        if show { "Visible" } else { "Hidden" },
                        [k, if show { a } else { b }, 0, 0, 0]
                    )
                );
            }
            pair!(3, "Press F3 + Q");
        }
        11 => {
            pair!(0, settings.simulation_distance);
            if ok(1) {
                let effects = game.requested_post_effects();
                if !effects.is_empty() {
                    pair!(1, effects.join(", "));
                }
            }
            if settings.horizon.lod_distance > 0 {
                pair!(2, settings.horizon.lod_distance);
            }
        }
        12 => {
            pair!(
                0,
                chrono::Local::now().format(m.clock_format(number("debug_clock")))
            );
            pair!(1, format!("Horizon (Rust {}-bit)", usize::BITS));
            if let Some((_, mem, rate)) = metrics {
                let pct = mem.used.saturating_mul(100) / mem.max.max(1);
                let tint = if !m.memory_color(enabled("debug_memory")) {
                    v
                } else if pct < 60 {
                    bf::GREEN
                } else if pct < 90 {
                    bf::YELLOW
                } else {
                    bf::RED
                };
                line!(
                    2,
                    label(
                        names[2],
                        format!("{pct}% {}/{} MB", mem.used >> 20, mem.max >> 20),
                        [k, tint, 0, 0, 0]
                    )
                );
                pair!(3, format!("{} MB/s", rate / (1 << 20)));
                pair!(4, format!("{} MB", mem.allocated >> 20));
            }
            pair!(5, CPU.get_or_init(horizon_client::crash::cpu));
            if let Some(r) = &game.renderer {
                let info = &r.info;
                pair!(
                    6,
                    format!(
                        "{} x {} ({})",
                        size[0],
                        size[1],
                        overlay::vendor_name(info.vendor)
                    )
                );
                pair!(7, &info.name);
                let gpu = game.gpu_utilization.percent();
                if gpu.is_finite() && gpu >= 0. {
                    pair!(8, format!("{gpu:.0}%"));
                }
                pair!(9, format!("{:?}", info.backend));
                if !info.driver_info.is_empty() {
                    pair!(10, &info.driver_info);
                } else if !info.driver.is_empty() {
                    pair!(10, &info.driver);
                }
            }
        }
        13 => {
            pair!(0, format!("{}%", settings.horizon.resolution_scale));
            if let Some(window) = game.window.as_ref() {
                let s = window.inner_size();
                pair!(1, format!("{} x {}", s.width, s.height));
            }
            if let Some(refresh) = game.debug_refresh_rate() {
                pair!(
                    2,
                    format!("{} Hz", overlay::refresh_rate_label(refresh as f64 / 1000.))
                );
            }
        }
        14 => {
            let mut state = |i: usize,
                             position: [i32; 3],
                             name: &str,
                             props: Vec<(&str, &str)>,
                             tags: Vec<String>| {
                line!(
                    i,
                    label(
                        names[i],
                        format!("{}, {}, {}", position[0], position[1], position[2]),
                        colors
                    )
                );
                pair!(i + 1, name);
                if ok(i + 2) {
                    for (key, value) in props {
                        let tint = match value {
                            "true" => bf::GREEN,
                            "false" => bf::RED,
                            _ => v,
                        };
                        rows.push(Some(label(key, value, [k, tint, 0, 0, 0])));
                    }
                }
                if ok(i + 3) {
                    for tag in tags {
                        rows.push(Some(span(tag, v)));
                    }
                }
                if ok(i + 4) {
                    rows.push(None);
                }
            };
            if let Some(pos) = game.debug_block_hit()
                && let Some(s) = game
                    .pack
                    .assets
                    .registry
                    .state(game.world.block(pos[0], pos[1], pos[2]))
            {
                let tags = if ok(3) {
                    overlay::tag_lines(&game.items().block_tags, &s.name)
                } else {
                    vec![]
                };
                state(
                    0,
                    pos,
                    &s.name,
                    s.properties
                        .iter()
                        .map(|(k, v)| (k.as_str(), v.as_str()))
                        .collect(),
                    tags,
                );
            }
            if let Some(pos) = game.debug_fluid_hit() {
                let (name, props) = game.fluid_state(pos);
                let tags = if ok(8) {
                    overlay::tag_lines(&game.items().fluid_tags, &name)
                } else {
                    vec![]
                };
                state(
                    5,
                    pos,
                    &name,
                    props.iter().map(|(k, v)| (*k, v.as_str())).collect(),
                    tags,
                );
            }
            if ok(10)
                && let Some((kind, _)) = game.debug_crosshair_entity()
            {
                pair!(10, kind);
            }
        }
        _ => (),
    }
}
