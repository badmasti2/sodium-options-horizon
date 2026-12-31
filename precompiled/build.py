"""Package a verified public launcher build for Windows x64. See docs/BUILD.md."""

import hashlib
import json
import os
import shutil
import subprocess
import sys
import tempfile
import zipfile
from pathlib import Path

root = Path(__file__).resolve().parents[1]
ver = Path(sys.argv[1]).resolve()
launcher = ver.parents[1]
output = root / "dist"
temp = tempfile.TemporaryDirectory(dir=output)
scratch = Path(temp.name)
bundle = scratch / "package"
source = bundle / "patch-source"
source.mkdir(parents=True)
(stage,) = (launcher / "native/prebuilt-build").glob("rustc-66610a21ef0f-*")
sdk = launcher / "native/prebuilt-package"
rust = launcher / "rust/1.99.1-x86_64-pc-windows-gnu"
os.environ["PATH"] = os.pathsep.join(
    [str(rust / "mingw64/bin"), str(rust / "bin"), str(ver), os.environ["PATH"]]
)
meta = json.loads((ver / "native-mods.json").read_text())
if meta["horizon"] != "66610a21ef0f07dd79a9c333f58d96a10c3b4186" or [
    m["id"] for m in meta["mods"]
] != ["sodium_options"]:
    raise ValueError("Use a clean, pinned build containing only sodium_options")
if {lib["file"] for lib in meta["libraries"]} != {
    "sodium_options.dll",
    "horizon_patch.dll",
}:
    raise ValueError("Unexpected native libraries")
if not __debug__:
    raise RuntimeError("Validation requires Python without -O")


def sha(f):
    return hashlib.sha256(f.read_bytes()).hexdigest()


assert (
    sha(output / "sodium_options.hmod")
    == "ad0e2abb63c013ae533c40cf5da4824879a711191ed9992cd5ab791775d2ee00"
)
with zipfile.ZipFile(output / "sodium_options.hmod") as z:
    for name in z.namelist():
        assert (
            ver / "horizon-native-mods/sodium_options" / name
        ).read_bytes() == z.read(name), name
    z.extractall(bundle / "horizon-native-mods/sodium_options")
for lib in meta["libraries"]:
    assert sha(stage / lib["file"]) == lib["sha256"], lib
src = stage / "staged/sodium_options/src"
for f in (ver / "horizon-native-mods/sodium_options/src").rglob("*.rs"):
    actual = (
        src / f.relative_to(ver / "horizon-native-mods/sodium_options/src")
    ).read_bytes()
    assert (
        actual.startswith(f.read_bytes())
        if f.name == "lib.rs"
        else actual == f.read_bytes()
    ), f
for f, name in [
    (stage / "patch-applied/horizon_patched/src/lib.rs", "patched.rs"),
    (stage / "patch-applied/horizon_patched_client_render/src/lib.rs", "patched_client_render.rs"),
    (stage / "horizon_patch.rs", "horizon_patch.rs"),
    (src / "__horizon_entry.rs", "__horizon_entry.rs"),
    (src / "lib.rs", "lib.rs"),
]:
    shutil.copyfile(f, source / name)
for name in ["LICENSE", "LICENSES/GPL-3.0.txt", "THIRD_PARTY_NOTICES.md"]:
    shutil.copyfile(
        launcher / "native/source" / meta["horizon"] / name,
        source / ("HORIZON-" + Path(name).name),
    )
flags = [
    "--edition",
    "2024",
    "-C",
    "prefer-dynamic",
    "-C",
    "opt-level=3",
    "-L",
    f"dependency={sdk}/deps",
    "-L",
    f"dependency={sdk}/host",
    "-L",
    f"dependency={scratch}",
    "-L",
    f"native={sdk}/native",
    "--remap-path-prefix",
    f"{launcher}=horizon",
    "--remap-path-prefix",
    f"{scratch}=build",
]


def compile(crate, kind, file, *extra):
    args = [
        rust / "bin/rustc.exe",
        *flags,
        "--crate-type",
        kind,
        "--crate-name",
        crate,
        "--out-dir",
        scratch,
        *extra,
        file,
    ]
    res = subprocess.run(args, check=False, capture_output=True, cwd=launcher)
    if res.returncode:
        print(
            res.stderr.decode(errors="replace").replace(str(launcher), "launcher")[
                :1400
            ]
        )
        raise SystemExit(res.returncode)


api = ["--extern", f"mod_api={sdk}/deps/mod_api.dll"]
compile(
    "sodium_options",
    "dylib",
    src / "lib.rs",
    "-C",
    "metadata=sodium_options",
    *api,
    "--extern",
    f"mod_vocab={sdk}/deps/mod_vocab.dll",
)
features = [
    "audio",
    "client-lib-default",
    "controllers",
    "friends",
    "horizon-extras",
    "system-allocator",
]
def sdk_metadata(name):
    (item,) = (sdk / "deps").glob(f"lib{name}-*.rmeta")
    return f"{name}={item}"


for crate in ("horizon_patched", "horizon_patched_client_render"):
    externs = (stage / f"{crate}.externs").read_text().replace(str(stage), str(scratch))
    deps = scratch / f"{crate}.externs"
    deps.write_text(externs)
    (source / deps.name).write_text(
        externs.replace(str(scratch), "$BUILD").replace(str(sdk), "$SDK")
    )
    compile(
        crate,
        "rlib",
        stage / f"patch-applied/{crate}/src/lib.rs",
        "--cap-lints",
        "allow",
        *[v for f in features for v in ("--cfg", f'feature="{f}"')],
        f"@{deps}",
    )
compile(
    "horizon_patch",
    "dylib",
    stage / "horizon_patch.rs",
    "--extern", sdk_metadata("horizon_client"),
    "--extern", f"horizon_mod_host={sdk}/deps/horizon_mod_host.dll",
    "--extern", sdk_metadata("horizon_mod_package"),
    *api,
    "--extern", f"mod_vocab={sdk}/deps/mod_vocab.dll",
    "--extern", f"horizon_patched={scratch}/libhorizon_patched.rlib",
    "--extern", f"horizon_patched_client_render={scratch}/libhorizon_patched_client_render.rlib",
)
for lib in meta["libraries"]:
    file = lib["file"]
    shutil.copyfile(scratch / file, bundle / file)
    lib["sha256"] = sha(bundle / file)
    print(file, lib["sha256"])
(bundle / "native-mods.json").write_text(
    json.dumps(meta, separators=(",", ":")) + "\n", encoding="utf8"
)
runtime = {
    f.name: sha(f)
    for f in sorted(ver.iterdir())
    if (f.suffix == ".dll" or f.name in ("horizon-client.exe", "horizon-wasm-std.wasm"))
    and f.name not in ("sodium_options.dll", "horizon_patch.dll")
}
(bundle / "runtime.json").write_text(
    json.dumps(runtime, indent=2) + "\n", encoding="ascii"
)
shutil.copyfile(root / "precompiled/Prepare.ps1", bundle / "Prepare.ps1")
shutil.copyfile(root / "precompiled/README.md", bundle / "README.md")
archive = output / "sodium-options-horizon-1.1.1-windows-x64.zip"
with zipfile.ZipFile(archive, "w") as z:
    for f in sorted(bundle.rglob("*")):
        if not f.is_file():
            continue
        data = f.read_bytes()
        for value in [str(Path.home()), str(root), str(launcher), str(scratch)]:
            for enc in ["utf-8", "utf-16-le"]:
                if value.lower().encode(enc) in data.lower():
                    raise ValueError(f"Local path in {f.name}")
        entry = zipfile.ZipInfo(f.relative_to(bundle).as_posix())
        entry.compress_type = zipfile.ZIP_DEFLATED
        z.writestr(entry, data)
print(sha(archive), archive.name)
temp.cleanup()
