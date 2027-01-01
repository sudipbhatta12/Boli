"""Build a release archive from an explicit allowlist after compiling and testing."""

from pathlib import Path
import hashlib
import platform
import sys
import zipfile

arch = platform.machine().lower().replace("amd64", "x86_64").replace("aarch64", "arm64")
name = f"Boli-{platform.system().replace('Darwin', 'macOS')}-{arch}"
suffix = {"win32": ".dll", "darwin": ".dylib"}.get(sys.platform, ".so")
files = [
    Path(f)
    for f in [
        "desktop.py",
        "engine.py",
        "tests.py",
        "models.py",
        "models.json",
        "requirements.txt",
        "setup_boli.py",
        "README.md",
        "boli_core" + suffix,
    ]
]
files += [
    Path("assets", f)
    for f in (
        "boli.png",
        "boli.icns",
        "boli.ico",
        "dawn.png",
        "day.png",
        "dusk.png",
        "night.png",
    )
]
if sys.platform == "linux":
    files += [
        Path("install-linux.sh"),
        Path("build.py"),
        *Path("native").glob("*.rs"),
        Path("native/style.css"),
        Path("native/boli-login.service"),
    ]
Path("dist").mkdir(exist_ok=True)
path = Path("dist", name + ".zip")
with zipfile.ZipFile(path, "w", compression=zipfile.ZIP_DEFLATED) as z:
    for file in files:
        z.write(file, f"{name}/{file.as_posix()}")
    if sys.platform == "win32":
        z.writestr(
            f"{name}/Start Boli.cmd",
            '@echo off\r\ncd /d "%~dp0"\r\npy -3.12 setup_boli.py\r\nif errorlevel 1 pause\r\n',
        )
    else:
        launch = zipfile.ZipInfo(f"{name}/Start Boli.command")
        launch.external_attr = 0o100755 << 16
        z.writestr(
            launch,
            '#!/bin/sh\nset -e\ncd "$(dirname "$0")"\nexec python3.12 setup_boli.py\n',
        )
print(name, hashlib.sha256(path.read_bytes()).hexdigest())
