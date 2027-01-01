"""Rebuild the launcher's staged Windows native mod with path remapping."""
import hashlib,json,os,shutil,subprocess,sys,zipfile,io
from pathlib import Path

root=Path(__file__).resolve().parents[1]
ver=Path(sys.argv[1]).resolve()
launcher=ver.parents[1]
meta=json.loads((ver/"native-mods.json").read_text())
if meta["horizon"]!="66610a21ef0f07dd79a9c333f58d96a10c3b4186" or [(x["id"],x["version"]) for x in meta["mods"]]!=[("sodium_options","2.0.1")]:
    raise ValueError("Use the matching v2.0.1 launcher build")
libs={"sodium_options.dll","horizon_patch.dll"}
if {l["file"] for l in meta["libraries"]}!=libs:
    raise ValueError("Unexpected libraries")
target=meta["rust_target"]
rust=launcher/"rust"/(meta["rust"]+"-"+target)
exe=Path(os.environ["LOCALAPPDATA"])/"Programs/Horizon Launcher/horizon-launcher.exe"
stage=Path(sys.argv[2]).resolve()
dist=root/"dist"
build=Path(sys.argv[3]).resolve()
home=Path.home()
def sha(data):
    return hashlib.sha256(data).hexdigest()

mod=dist/"sodium_options.hmod"
if sha(mod.read_bytes())!="0f7a72cb261a2343ae1eede799a7cdf26278f7735d98211894d3d3fad4b836db":
    raise ValueError("Unexpected public archive")
files={}
with zipfile.ZipFile(mod) as z:
    for f in z.namelist():
        filename="horizon-native-mods/sodium_options/"+f
        if z.read(f)!=(ver/filename).read_bytes():
            raise ValueError(f)
        files[filename]=z.read(f)
        if f.startswith("src/") and f.endswith(".rs"):
            staged=(stage/"native-api/sodium_options"/f).read_bytes()
            if not staged.startswith(z.read(f)):
                raise ValueError("Different source in staging: "+f)
env=dict(os.environ)
env.update(CARGO_HOME=str(launcher/"cargo"),RUSTC=str(rust/"bin/rustc.exe"),
           RUSTC_WRAPPER=str(exe),HORIZON_NATIVE_REGISTRY_RUSTC_PLAN=str(stage/"rustc-plan.json"),
           PATH=os.pathsep.join([str(rust/"mingw64/bin"),str(rust/"bin"),str(ver),env["PATH"]]))
env["CARGO_ENCODED_RUSTFLAGS"]="\x1f".join("--remap-path-prefix="+x+"=/build" for x in [str(home),home.as_posix(),str(launcher),str(stage),str(build)])
subprocess.run([rust/"bin/cargo.exe","build","--workspace","--no-default-features","--lib","--offline","--locked","--release","--target",target,"--target-dir",build],env=env,cwd=stage,check=True)
for lib in meta["libraries"]:
    name=lib["file"]
    # GNU import-library symbols can still encode the build directory.
    clean=build/("public-"+name)
    subprocess.run([rust/"mingw64/bin/strip.exe","--strip-all","-o",clean,build/target/"release"/name],env=env,check=True)
    files[name]=clean.read_bytes()
    lib["sha256"]=sha(files[name])
for f in ["Prepare.ps1","README.md"]:
    files[f]=(root/"precompiled"/f).read_bytes()
for f in ["LICENSE","LICENSES/GPL-3.0.txt","THIRD_PARTY_NOTICES.md"]:
    files["patch-source/HORIZON-"+Path(f).name]=(launcher/"native/source"/meta["horizon"]/f).read_bytes()
for f in ["src/lib.rs","fnr/patch-applied/horizon_patched/src/lib.rs","fnr/patch-applied/horizon_patched_client_render/src/lib.rs","native-api/sodium_options/src/lib.rs","native-api/sodium_options/src/__horizon_entry.rs"]:
    files["patch-source/"+f]=(stage/f).read_bytes()
files["native-mods.json"]=json.dumps(meta).encode()
files["runtime.json"]=json.dumps({f.name:sha(f.read_bytes()) for f in sorted(ver.iterdir()) if (f.suffix==".dll" or f.name in ("horizon-client.exe","horizon-wasm-std.wasm")) and f.name not in libs}).encode()
buf=io.BytesIO()
with zipfile.ZipFile(buf,"w") as archive:
    for name,data in sorted(files.items()):
        for path in [home,root,launcher,build,stage]:
            for value in [str(path),path.as_posix(),str(path).replace(":","_").replace(chr(92),"_")]:
                if any(value.lower().encode(enc) in data.lower() for enc in ["utf8","utf-16-le"]):
                    raise ValueError("Local path in "+name)
        archive.writestr(zipfile.ZipInfo(name),data,compress_type=zipfile.ZIP_DEFLATED)
archive_path=dist/"sodium-options-horizon-2.0.1-windows-x64.zip"
archive_path.write_bytes(buf.getvalue())
print(sha(archive_path.read_bytes()),archive_path.name)
