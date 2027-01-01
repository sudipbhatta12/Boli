"""One-time download of pinned data files only. Never fetch executable model code."""

import sys, json, hashlib, urllib.request
from engine import BASE, MODELS


def valid(p, spec):
    if not p.exists() or p.stat().st_size != spec["size"]:
        return False
    if not spec["sha256"]:
        return True
    with p.open("rb") as f:
        return hashlib.file_digest(f, "sha256").hexdigest() == spec["sha256"]


def defaults():
    groups = json.loads((BASE / "models.json").read_text())
    return [
        (MODELS / group / name.split("/")[-1], spec)
        for group in ("detector", "indic", "shruti")
        for name, spec in groups[group].items()
    ]


def complete():
    return all(
        path.is_file() and path.stat().st_size == spec["size"]
        for path, spec in defaults()
    )


def install(extended=False, progress=None):
    received = 0
    total = sum(spec["size"] for _, spec in defaults())
    for group, files in json.loads((BASE / "models.json").read_text()).items():
        if group in ["english-gpu", "indic-gpu"] and "--cuda" not in sys.argv:
            continue
        if group == "neptrans" and not extended:
            continue
        for name, spec in files.items():
            dest = MODELS / group / name.split("/")[-1]
            if valid(dest, spec):
                received += spec["size"]
                continue
            dest.parent.mkdir(parents=True, exist_ok=True)
            print("Downloading", group, dest.name, flush=True)
            tmp = dest.with_name(dest.name + ".partial")
            with (
                urllib.request.urlopen(spec["url"], timeout=90) as r,
                tmp.open("wb") as f,
            ):
                while block := r.read(512 * 1024):
                    f.write(block)
                    received += len(block)
                    if progress:
                        progress(received, total)
            if not valid(tmp, spec):
                raise RuntimeError("Incomplete download. Run setup again.")
            tmp.replace(dest)


if __name__ == "__main__":
    install("--mixed" in sys.argv)
