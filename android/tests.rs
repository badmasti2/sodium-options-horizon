use super::*;
use horizon_native_abi::{ABI, Str};
use std::ffi::c_void;

#[derive(Default)]
struct Output {
    lines: Vec<String>,
    options: Vec<(String, String)>,
    commands: usize,
}

extern "C" fn ignore(_: *mut c_void, _: Str) {}
extern "C" fn command(ctx: *mut c_void, _: Str) {
    unsafe {
        (*ctx.cast::<Output>()).commands += 1;
    }
}
extern "C" fn hud(ctx: *mut c_void, line: Str, _: u32) {
    unsafe {
        (*ctx.cast::<Output>()).lines.push(line.as_str().to_owned());
    }
}
extern "C" fn option(ctx: *mut c_void, key: Str, value: Str) {
    unsafe {
        (*ctx.cast::<Output>())
            .options
            .push((key.as_str().into(), value.as_str().into()));
    }
}

#[test]
fn host_callbacks() {
    let dir = std::env::temp_dir().join(format!("sodium-mobile-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let mut output = Output::default();
    // All the borrowed data outlives the calls through the exported entry point.
    let mut host = Host {
        abi: ABI,
        ctx: std::ptr::from_mut(&mut output).cast(),
        log: ignore,
        chat: ignore,
        hud_line: hud,
        set_option: option,
        run_command: command,
        data_dir: Str::new(dir.to_str().unwrap()),
    };
    let table = unsafe { &*horizon_mod_entry(&mut host) };
    assert_eq!(table.abi, 4);
    let run = |host: &mut Host, text| table.command.unwrap()(table.state, host, Str::new(text));
    let draw = |host: &mut Host, game: &State| table.hud.unwrap()(table.state, host, game);
    let state = State {
        in_world: true,
        playing: true,
        x: -0.1,
        z: -16.5,
        yaw: -90.,
        dimension: 1,
        aim_hit: true,
        aim_block: [5, 6, 7],
        ..Default::default()
    };
    draw(&mut host, &state);
    assert!(output.lines.is_empty() && output.options.is_empty());
    assert!(!run(&mut host, "sodiumx on"));
    assert!(run(&mut host, "sodium culling sync extra"));
    assert!(output.options.is_empty() && !dir.join("settings.txt").exists());
    assert!(run(&mut host, "sodium hud on"));
    draw(&mut host, &State::default());
    assert!(output.lines.is_empty());
    draw(&mut host, &state);
    assert_eq!(output.lines.len(), 5);
    assert_eq!(output.lines[1], "Chunk: -1 -2 | Local: 15 15");
    assert!(output.lines[2].starts_with("Facing: East"));
    assert!(output.lines[3].contains("Nether"));
    assert_eq!(output.lines[4], "Target: 5 6 7");
    assert!(run(&mut host, "sodium target off"));
    assert!(run(&mut host, "sodium culling async"));
    assert!(run(&mut host, "sodium hide-tags on"));
    output.options.clear();
    output.lines.clear();
    let mut reload = Mobile::new(&mut host);
    reload.hud(&mut host, &state);
    assert_eq!(output.lines.len(), 4);
    assert_eq!(
        output.options,
        [
            (options::ENTITY_CULLING.into(), "async".into()),
            (options::HIDE_OCCLUDED_NAME_TAGS.into(), "true".into())
        ]
    );
    output.options.clear();
    table.tick.unwrap()(
        table.state,
        &mut host,
        &State {
            ticks: 200,
            ..state
        },
    );
    assert_eq!(output.options.len(), 2);
    assert_eq!(output.commands, 0);
    fs::remove_file(dir.join("settings.txt")).unwrap();
    fs::remove_dir(dir).unwrap();
    assert!(reload.command(&mut host, "sodium hud off"));
    assert_eq!(reload.settings["hud"], "on");
}
