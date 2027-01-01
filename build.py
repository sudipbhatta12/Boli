"""Build Boli's local Rust library for the current Python and architecture."""

import os, sys, pathlib, subprocess

base = pathlib.Path(__file__).resolve().parent
os.chdir(base)
args = [
    "rustc",
    "--edition=2021",
    "--crate-type=cdylib",
    "native/bridge.rs",
    "-O",
    "-C",
    "strip=symbols",
    "-o",
]
if sys.platform == "win32":
    args += [
        "boli_core.dll",
        "-L",
        str(pathlib.Path(sys.base_prefix) / "libs"),
        "-l",
        f"python{sys.version_info.major}{sys.version_info.minor}",
    ]
elif sys.platform == "darwin":
    args += [
        "boli_core.dylib",
        "-C",
        "link-arg=-undefined",
        "-C",
        "link-arg=dynamic_lookup",
    ]
else:
    args += ["boli_core.so"]
subprocess.run(args, check=True)
