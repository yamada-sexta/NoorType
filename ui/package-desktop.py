"""Build a standalone archive for the current desktop platform."""

import json
import platform
import plistlib
from pathlib import Path
import shutil
import subprocess
import tempfile

UI = Path(__file__).resolve().parent
OUTPUT = UI / "build"


def mac_bundle(root, binary, version):
    bundle = root / "NoorType.app"
    contents = bundle / "Contents"
    (contents / "MacOS").mkdir(parents=True)
    shutil.copy2(binary, contents / "MacOS" / binary.name)
    info = {
        "CFBundleIdentifier": "com.nqind.noortype",
        "CFBundleExecutable": binary.name,
        "CFBundleName": "NoorType",
        "CFBundlePackageType": "APPL",
        "CFBundleShortVersionString": version,
        "CFBundleVersion": version,
        "NSHighResolutionCapable": True,
    }
    (contents / "Info.plist").write_bytes(plistlib.dumps(info))
    subprocess.run(["codesign", "--force", "--sign", "-", bundle], check=True)


def main():
    system = {"Linux": "linux", "Windows": "windows", "Darwin": "macos"}[
        platform.system()
    ]
    arch = {"amd64": "x86_64", "arm64": "aarch64"}.get(
        platform.machine().lower(), platform.machine().lower()
    )
    target = OUTPUT / "desktop"
    subprocess.run(
        [
            "cargo",
            "build",
            "--locked",
            "--release",
            "--bin",
            "noortype",
            "--target-dir",
            target,
        ],
        cwd=UI,
        check=True,
    )
    manifest = subprocess.check_output(
        ["cargo", "metadata", "--format-version=1", "--locked", "--no-deps"], cwd=UI
    )
    version = json.loads(manifest)["packages"][0]["version"]
    binary = (
        target / "release" / ("noortype.exe" if system == "windows" else "noortype")
    )
    name = f"noortype-{system}-{arch}"
    with tempfile.TemporaryDirectory(dir=OUTPUT) as tmp:
        root = Path(tmp) / name
        root.mkdir()
        if system == "macos":
            mac_bundle(root, binary, version)
        else:
            shutil.copy2(binary, root)
        if system == "linux":
            shutil.copy2(UI / "ibus.py", root)
            for font in ("symbols.ttf", "quicksand.ttf"):
                shutil.copy2(UI.parent / "app/src/main/assets/font" / font, root)
        for file in [
            "LICENSE",
            "README.md",
            "THIRD_PARTY.md",
            "app/src/main/assets/font/OFL.txt",
            "app/src/main/assets/font/Material-LICENSE.txt",
        ]:
            shutil.copy2(UI.parent / file, root)
        commit = subprocess.check_output(
            ["git", "rev-parse", "HEAD"], cwd=UI, text=True
        ).strip()
        (root / "SOURCE.txt").write_text(
            f"NoorType {version}\nhttps://github.com/yamada-sexta/NoorType/tree/{commit}\n",
            encoding="utf-8",
        )
        fmt = "gztar" if system == "linux" else "zip"
        print(shutil.make_archive(str(OUTPUT / name), fmt, tmp, name))


if __name__ == "__main__":
    main()
