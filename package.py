"""Package the native source mod with Python 3.11+ and no third-party modules."""
from argparse import ArgumentParser
from hashlib import sha256
from pathlib import Path
import tomllib
from zipfile import ZIP_STORED, ZipFile, ZipInfo

ROOT = Path(__file__).resolve().parent


# Optional, exact inputs for a personal build. Never run or extract a JAR.
ICONS = {
    "animatica.png": [
        "animatica-0.8.0-beta.1-26.4-fabric.jar",
        "assets/animatica/icon.png",
        "7a4a81c99be7dc0ffd9c0e44feae70b39c4adffb70b980bd719c77bd95182a17"
    ],
    "betterblockentities.png": [
        "bbe-fabric-1.5.1-mc26.4.jar",
        "assets/betterblockentities/icon.png",
        "0e1c4693dd40c8faf1c09c98020982d2c3b7cd0dad17977f0c299570c7ddad9d"
    ],
    "continuity.png": [
        "continuity-3.0.1+26.3.jar",
        "assets/continuity/icon.png",
        "2a317adf1375550e985fef4db8b21c29cfad796341976b25e58cbe3fd56e9935"
    ],
    "fusion.png": [
        "fusion-1.3.20-fabric-mc26.4.jar",
        "fusion.png",
        "03c51a1dc2bf25fe52040c36c798bc38028b08b7373acd87d49c1adc2a0a0401"
    ],
    "iris.png": [
        "iris-fabric-1.12.5-mc26.4.1.jar",
        "assets/iris/textures/gui/config-icon-mono.png",
        "aa9b08dc5742787f04d946a56b01cf6195568b2cb7695fa411e383d0bd41a349"
    ],
    "moreculling.png": [
        "moreculling-fabric-26.4-1.10.0-beta.1.jar",
        "assets/moreculling/more_culling.png",
        "8824f1832ad8322a1e63a3112b6b2def0c75f86ab6a97db016eaaced0b841de9"
    ],
    "skinlayers3d.png": [
        "skinlayers3d-fabric-1.12.0-mc26.4.jar",
        "icon.png",
        "3e31456469e7b56a692625555e8645664ae019fd6cbd85a1904a36306dcce75a"
    ],
    "sodium-extra.png": [
        "sodium-extra-fabric-0.9.10-mc26.4.1.jar",
        "assets/sodium-extra/textures/icon.png",
        "8d6504d6e913cd232042432b33539ba725337c5b64a8cccc118b1ffcf58394b9"
    ],
    "sodium.png": [
        "sodium-fabric-0.9.4-mc26.4.jar",
        "config-icon.png",
        "cdea65424b7676637b66f0bf2d65348f461f6055996d1ac60fc7acb079f386c3"
    ]
}


def personal_icons(folder):
    for name, (jar, path, expected) in ICONS.items():
        with ZipFile(folder / jar) as source:
            if source.getinfo(path).file_size > 1024 * 1024:
                raise ValueError(f"Unexpected icon size in {jar}")
            data = source.read(path)
            if sha256(data).hexdigest() != expected:
                raise ValueError(f"Unexpected icon in {jar}")
            yield "assets/sodium_options/textures/gui/sprites/" + name, data


def package(icon_folder=None):
    manifest = tomllib.loads((ROOT / "horizon-mod.toml").read_text("utf-8"))
    cargo = tomllib.loads((ROOT / "Cargo.toml").read_text("utf-8"))
    if manifest["id"] != "sodium_options" or manifest["version"] != cargo["package"]["version"]:
        raise ValueError("Check the mod ID and package versions")
    files = {"Cargo.toml", "horizon-mod.toml", "LICENSE",
             "icon.png", "assets/sodium_options/lang/en_us.json"}
    files.update(p.relative_to(ROOT).as_posix() for p in (ROOT / "src").rglob("*.rs"))
    files.update(p.relative_to(ROOT).as_posix() for p in
                 (ROOT / "assets/sodium_options/textures/gui/sprites").glob("*.png"))
    native = manifest["native"]
    required = {"src/lib.rs"}
    required.update(m["helper"] for m in native["mixin"])
    required.update(m["source"] for m in native["module"])
    if not required.issubset(files):
        raise ValueError(f"Missing native sources: {sorted(required - files)}")

    extra = dict(personal_icons(icon_folder)) if icon_folder else {}
    path = ROOT / ("dist/private/sodium_options.hmod" if extra else "dist/sodium_options.hmod")
    path.parent.mkdir(exist_ok=True)
    with ZipFile(path, "w", compression=ZIP_STORED) as archive:
        for name in sorted(files | extra.keys()):
            source = ROOT / name
            if source.is_symlink() or not source.resolve().is_relative_to(ROOT):
                raise ValueError(f"Unexpected link: {name}")
            data = extra[name] if name in extra else source.read_bytes()
            if name == "LICENSE" and extra:
                data += b"\nPersonal build only. Additional icons from local JARs retain their original terms. Do not redistribute.\n"
                data += "".join(f"{k}: {v[0]}\n" for k, v in ICONS.items()).encode()
            if source.suffix != ".png":
                data = data.replace(b"\r\n", b"\n")
            info = ZipInfo(name, (1980, 1, 1, 0, 0, 0))
            info.create_system = 3
            info.external_attr = 0o100644 << 16
            archive.writestr(info, data)

    with ZipFile(path) as archive:
        if archive.testzip() or archive.namelist() != sorted(files | extra.keys()):
            raise ValueError("Archive verification failed")
    print(f"{sha256(path.read_bytes()).hexdigest()}  {path.name}")


if __name__ == "__main__":
    parser = ArgumentParser(description=__doc__)
    parser.add_argument("--icons-from", type=Path, help="Local JAR folder for a private build only")
    package(parser.parse_args().icons_from)
