"""Build the app, verify its bundled imports and UI, then archive it for release."""

from pathlib import Path
import platform
import sys
import subprocess
import shutil

osname = platform.system().replace("Darwin", "macOS")
arch = platform.machine().lower().replace("amd64", "x86_64").replace("aarch64", "arm64")
mac = sys.platform == "darwin"
win = sys.platform == "win32"
core = "boli_core" + (".dll" if win else ".dylib" if mac else ".so")
args = [
    sys.executable,
    "-m",
    "PyInstaller",
    "--noconfirm",
    "--onedir",
    "--name",
    "Boli",
    "--add-data",
    "assets:assets",
    "--add-data",
    "models.json:.",
    "--add-binary",
    core + ":.",
    "--copy-metadata",
    "onnx-asr",
    "--collect-all",
    "faster_whisper",
    "--collect-all",
    "onnx_asr",
    "--collect-all",
    "shruti_onnx",
    "--collect-all",
    "pynput",
    "--collect-all",
    "ctranslate2",
    "--hidden-import",
    "onnxruntime",
    "--hidden-import",
    "PIL._tkinter_finder",
    "--hidden-import",
    "PIL._imagingtk",
    "--exclude-module",
    "torch",
    "--exclude-module",
    "matplotlib",
]
if mac or win:
    args += ["--windowed", "--icon", "assets/boli." + ("icns" if mac else "ico")]
if mac:
    args += ["--osx-bundle-identifier", "io.github.sudipbhatta12.boli"]
subprocess.run([*args, "launch.py"], check=True)
dist = Path("dist").resolve()
name = dist / f"Boli-{osname}-{arch}-app"
app = dist / ("Boli.app" if mac else "Boli")
if mac:
    subprocess.run(
        [
            "plutil",
            "-replace",
            "NSMicrophoneUsageDescription",
            "-string",
            "Boli uses the microphone for offline dictation.",
            app / "Contents/Info.plist",
        ],
        check=True,
    )
    subprocess.run(["codesign", "--force", "--deep", "--sign", "-", app], check=True)
exe = app / ("Contents/MacOS/Boli" if mac else "Boli.exe" if win else "Boli")
marker = dist / "passed"
marker.unlink(missing_ok=True)
subprocess.run([exe, "--verify", marker], check=True, timeout=120)
assert marker.read_text() == "passed"
if mac:
    subprocess.run(
        [
            "ditto",
            "-c",
            "-k",
            "--sequesterRsrc",
            "--keepParent",
            app,
            str(name) + ".zip",
        ],
        check=True,
    )
else:
    shutil.make_archive(str(name), "zip" if win else "gztar", dist, app.name)
