"""Run the host tests, build an Android ARM64 library and verify its .hnmod."""
import hashlib
import json
import os
from pathlib import Path
import platform
import subprocess
import tempfile
from zipfile import ZIP_STORED, ZipFile, ZipInfo

ROOT = Path(__file__).resolve().parent
TARGET = "aarch64-linux-android"
MANIFEST = "horizon-native.json"
ABI = ROOT / "abi/lib.rs"
MOD = ROOT / "lib.rs"


def build(tmp, target=None):
    sysroot = subprocess.check_output(["rustc", "--print", "sysroot"], text=True).strip()
    flags = ["rustc", "--edition=2024", f"--remap-path-prefix={ROOT}=android",
             f"--remap-path-prefix={sysroot}=/rust"]
    if target:
        flags += ["--target", target, "-Copt-level=s", "-Ccodegen-units=1"]
    dep = tmp / "libhorizon_native_abi.rlib"
    subprocess.run(flags + ["--crate-name", "horizon_native_abi", "--crate-type=rlib",
                            ABI, "-o", dep], check=True)
    flags += ["--extern", f"horizon_native_abi={dep}", "--crate-name", "sodium_options_mobile", MOD]
    if not target:
        tests = tmp / ("tests.exe" if os.name == "nt" else "tests")
        subprocess.run(flags + ["--test", "-o", tests], check=True)
        subprocess.run([tests], check=True)
        return
    host = platform.system().lower() + "-x86_64"
    tools = Path(os.environ["ANDROID_NDK_HOME"]) / "toolchains/llvm/prebuilt" / host / "bin"
    ext = ".exe" if os.name == "nt" else ""
    lib = tmp / "libsodium_options_mobile.so"
    subprocess.run(flags + ["--crate-type=cdylib", "-Cstrip=symbols",
                            f"-Clinker={tools / ('clang' + ext)}",
                            f"-Clink-arg=--target={target}26",
                            "-Clink-arg=-Wl,-z,max-page-size=16384", "-o", lib], check=True)
    elf = subprocess.check_output([tools / ("llvm-readelf" + ext), "-h", "-l",
                                   "--dyn-syms", "--wide", lib], text=True)
    loads = [line.split() for line in elf.splitlines() if line.lstrip().startswith("LOAD ")]
    if ("AArch64" not in elf or not loads or any(int(row[-1], 0) < 16384 for row in loads)
            or not any("GLOBAL" in line and "UND" not in line and line.endswith(" horizon_mod_entry")
                       for line in elf.splitlines())):
        raise ValueError("Expected ARM64 ELF with 16 KB alignment and exported horizon_mod_entry")
    data = lib.read_bytes()
    if any(str(path).encode() in data for path in (ROOT, tmp, sysroot, Path.home())):
        raise ValueError("Local build path in library")
    return data


def package(binary):
    manifest = json.loads((ROOT / MANIFEST).read_text(encoding="utf8"))
    mod = manifest["id"]
    path = f"bin/{TARGET}/lib{mod}.so"
    if manifest["schema"] != 1 or manifest["binaries"] != {TARGET: path} or mod != "sodium_options_mobile":
        raise ValueError("Unexpected native manifest")
    license_text = (ROOT.parent / "LICENSE").read_text(encoding="utf8").split("Third-party notices")[0]
    license_text += "horizon-native-abi\n" + (ROOT / "abi/LICENSE").read_text(encoding="utf8")
    files = {MANIFEST: json.dumps(manifest, indent=2).encode(), path: binary,
             f"mixins/{mod}/LICENSE": license_text.encode()}
    dest = ROOT.parent / "dist" / f"{mod}.hnmod"
    dest.parent.mkdir(exist_ok=True)
    with ZipFile(dest, "w", ZIP_STORED) as z:
        for name, data in sorted(files.items()):
            info = ZipInfo(name)
            info.create_system = 3
            info.external_attr = 0o100644 << 16
            z.writestr(info, data)
    with ZipFile(dest) as z:
        if z.testzip() or z.namelist() != sorted(files) or z.read(path) != binary:
            raise ValueError("Bundle mismatch")
    print(hashlib.sha256(dest.read_bytes()).hexdigest(), dest.name)


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as tmp:
        build(Path(tmp))
        package(build(Path(tmp), TARGET))
