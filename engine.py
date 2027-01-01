"""Platform adapters for Boli. Audio stays on the machine, including retries."""

import ctypes as c
import sys, os, threading, multiprocessing as mp, wave, time
from pathlib import Path

BASE = Path(__file__).resolve().parent
DEFAULT = (
    Path.home()
    / ("Library/Application Support" if sys.platform == "darwin" else ".local/share")
    / "Boli Desktop"
)
if os.name == "nt":
    DEFAULT = Path(os.environ["LOCALAPPDATA"]) / "Boli"
HOME = Path(os.environ.setdefault("BOLI_HOME", str(DEFAULT)))
MODELS = Path(os.environ.setdefault("BOLI_MODELS", str(HOME / "models")))
if os.name != "nt":
    os.umask(0o077)
HOME.mkdir(parents=True, exist_ok=True)
os.environ.update(
    HF_HUB_OFFLINE="1",
    HF_HUB_DISABLE_TELEMETRY="1",
    OMP_NUM_THREADS="2",
    OPENBLAS_NUM_THREADS="1",
)
lib = c.PyDLL(
    str(
        BASE
        / ("boli_core" + {"win32": ".dll", "darwin": ".dylib"}.get(sys.platform, ".so"))
    )
)
lib.boli_free.argtypes = [c.c_void_p]
lib.boli_free.restype = None
lib.boli_speech.argtypes = [c.c_ubyte, c.c_char_p, c.c_size_t]
lib.boli_speech.restype = c.c_void_p
lib.boli_command.argtypes = [c.c_ubyte, c.c_uint64, c.c_char_p]
lib.boli_command.restype = c.c_void_p


def value(p):
    if p is None:
        raise RuntimeError(
            "Operation failed. Check installed models, file permissions and free space."
        )
    try:
        return c.string_at(p).decode()
    finally:
        lib.boli_free(p)


def cmd(op, ident=0, text=""):
    return value(lib.boli_command(ord(op), int(ident), text.replace("\0", "").encode()))


def write(path, data):
    tmp = path.with_suffix(".tmp")
    tmp.write_text(data, encoding="utf8")
    tmp.replace(path)


def read(path, default=""):
    try:
        return path.read_text(encoding="utf8")
    except FileNotFoundError:
        return default


def rows():
    d = HOME / "history"
    return (
        sorted(
            (p for p in d.iterdir() if p.name.isdigit() and p.is_dir()), reverse=True
        )
        if d.exists()
        else []
    )


def save_audio(blocks):
    staged = HOME / "capture.pending"
    with staged.open("wb") as f:
        f.write(bytes(44))
        for b in blocks:
            f.write(b)
        if f.tell() <= 44:
            raise ValueError("No audio")
    return HOME / "history" / cmd("I")


def imported(path):
    import av

    def pcm():
        with (
            open(path, "rb") as f,
            av.open(f, mode="r", options={"protocol_whitelist": "file,pipe"}) as src,
        ):
            resampler = av.AudioResampler(format="s16", layout="mono", rate=16000)
            for frame in src.decode(audio=0):
                frame.pts = None
                for dst in resampler.resample(frame):
                    yield dst.to_ndarray().astype("<i2", copy=False).tobytes()
            for dst in resampler.resample(None):
                yield dst.to_ndarray().astype("<i2", copy=False).tobytes()

    try:
        return save_audio(pcm())
    except Exception:
        (HOME / "capture.pending").unlink(missing_ok=True)
        raise


def worker(conn, cpu):
    if cpu:
        os.environ["CUDA_VISIBLE_DEVICES"] = "-1"
    try:
        import numpy as np

        while conn.poll(30):
            key, data = conn.recv()
            try:
                x = (np.frombuffer(data, dtype="<i2").astype("<f4") / 32768.0).tobytes()
                conn.send(value(lib.boli_speech(ord(key), x, len(x))))
            except Exception:
                conn.send(None)
    except (EOFError, BrokenPipeError):
        pass
    finally:
        conn.close()


class Speech:
    def __init__(self):
        self.p = None
        self.conn = None

    def stop(self):
        if self.p:
            if self.p.is_alive():
                self.p.terminate()
            self.p.join(2)
            self.conn.close()
            self.p = None

    def request(self, key, b):
        ctx = mp.get_context("spawn")
        for cpu in (False, True):
            try:
                if not self.p or not self.p.is_alive():
                    self.stop()
                    self.conn, other = ctx.Pipe()
                    self.p = ctx.Process(target=worker, args=(other, cpu), daemon=True)
                    self.p.start()
                    other.close()
                self.conn.send((key, b))
                if self.conn.poll(180):
                    reply = self.conn.recv()
                    if reply is not None:
                        return reply.split("\t", 1)
            except (OSError, EOFError):
                pass
            self.stop()
        raise RuntimeError("Could not transcribe. Audio saved for retry.")

    def transcribe(self, d, language, structured=True):
        phrases = []
        engines = []
        with wave.open(str(d / "audio.wav"), "rb") as f:
            buf = b""
            while True:
                buf += f.readframes(26 * 16000 - len(buf) // 2)
                if not buf:
                    break
                split = len(buf)
                if split >= 26 * 32000:
                    # Prefer a low-energy boundary in the final four seconds.
                    import array

                    def energy(j):
                        a = array.array("h", buf[j : j + 1600])
                        if sys.byteorder == "big":
                            a.byteswap()
                        return sum(x * x for x in a)

                    split = (
                        min(range(split - 128000, split - 1600, 1600), key=energy) + 800
                    )
                block, buf = buf[:split], buf[split:]
                engine, text = self.request(language, block)
                if text.strip():
                    phrases.append(text.strip())
                    if engine not in engines:
                        engines.append(engine)
                    write(d / "partial.txt", " ".join(phrases))
        if not phrases:
            raise RuntimeError("No speech detected. Audio saved.")
        raw = " ".join(phrases)
        text = cmd("F" if structured else "V", text=raw)
        cmd("S", d.name, " + ".join(engines) + "\t" + text)
        write(d / "raw.txt", raw)
        (d / "partial.txt").unlink(missing_ok=True)
        return text
