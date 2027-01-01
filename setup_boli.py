"""Set up a private runtime beside the unpacked application and start Boli."""

from pathlib import Path
import os
import subprocess
import sys
import venv


def main():
    if sys.version_info[:2] != (3, 12):
        raise SystemExit(
            "Please install 64-bit Python 3.12 with Tk and run this launcher again."
        )
    import tkinter  # Verify Tk before downloading models.

    os.chdir(Path(__file__).resolve().parent)
    env = Path(".venv")
    py = env / ("Scripts/python.exe" if os.name == "nt" else "bin/python")
    ready = env / ".ready"
    if not ready.exists():
        print(
            "Preparing Boli. First use needs internet for dependencies and speech models.",
            flush=True,
        )
        venv.create(env, with_pip=True)
        subprocess.run(
            [py, "-m", "pip", "install", "-r", "requirements.txt"], check=True
        )
        subprocess.run([py, "tests.py"], check=True)
        subprocess.run([py, "models.py"], check=True)
        ready.touch()
    subprocess.run([py, "desktop.py"], check=True)


if __name__ == "__main__":
    main()
