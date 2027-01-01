"""Boli desktop window. Tk uses native file dialogs and platform fonts."""

import json, os, platform, queue, sys, threading, time, wave
import tkinter as tk
from tkinter import ttk, filedialog, messagebox
from datetime import datetime
from pathlib import Path
from engine import (
    BASE,
    HOME,
    MODELS,
    Speech,
    cmd,
    read,
    write,
    rows,
    imported,
    save_audio,
)

MAC = sys.platform == "darwin"
ALT = "Option" if MAC else "Alt"
LANG = {
    "Auto": "A",
    "नेपाली · Indic": "I",
    "नेपाली · Shruti": "S",
    "English": "E",
}
if (MODELS / "neptrans/model.bin").exists():
    LANG["नेपाली · NepTrans"] = "N"


def mac_pill():
    """Nonactivating system glass panel. Fall back to a Tk indicator on older macOS."""
    import AppKit as k

    if not hasattr(k, "NSGlassEffectView"):
        return None
    r = k.NSScreen.mainScreen().visibleFrame()
    p = k.NSPanel.alloc().initWithContentRect_styleMask_backing_defer_(
        ((r.origin.x + r.size.width / 2 - 58, r.origin.y + 16), (116, 36)),
        k.NSWindowStyleMaskNonactivatingPanel,
        k.NSBackingStoreBuffered,
        False,
    )
    p.setOpaque_(False)
    p.setBackgroundColor_(k.NSColor.clearColor())
    p.setLevel_(k.NSFloatingWindowLevel)
    p.setIgnoresMouseEvents_(True)
    p.setReleasedWhenClosed_(False)
    v = k.NSGlassEffectView.alloc().initWithFrame_(((0, 0), (116, 36)))
    v.setCornerRadius_(18)
    label = k.NSTextField.labelWithString_("▏▃▅▂▇▃▅▂▏")
    label.setAlignment_(k.NSTextAlignmentCenter)
    label.setFrame_(((8, 8), (100, 20)))
    v.addSubview_(label)
    p.setContentView_(v)
    return p


class App:
    pages = ("Home", "Notetaker", "Meetings", "Insights", "Settings")

    def __init__(self, test=False):
        from PIL import Image, ImageTk

        self.root = tk.Tk()
        r = self.root
        r.title("बोली")
        r.geometry("1040x700")
        r.minsize(810, 520)
        self.icon = ImageTk.PhotoImage(
            Image.open(BASE / "assets/boli.png").resize((36, 36))
        )
        self.photo = ImageTk.PhotoImage(Image.open(BASE / "assets/boli.png"))
        r.iconphoto(True, self.photo)
        if os.name == "nt":
            r.iconbitmap(str(BASE / "assets/boli.ico"))
        self.scene = None
        self.warn = 0
        self.keylang = None
        self.keyname = None
        self.test = test
        self.lastkey = None
        self.offset = 0
        self.font = (
            "Helvetica Neue" if MAC else "Segoe UI" if os.name == "nt" else "Noto Sans"
        )
        self.events = queue.Queue()
        self.asr = Speech()
        self.rec = None
        self.busy = False
        self.pending = None
        self.selected = None
        self.edit = None
        self.edit_job = None
        self.down = None
        self.last = 0
        self.held = False
        self.listener = None
        self.page = "Home"
        self.status = tk.StringVar()
        self.glass = None
        self.pill = None
        self.mode = None
        self.cfg = {
            "copy": True,
            "key": ALT,
            "ne": "Off",
            "en": "Off",
            "theme": "Dark",
            "language": next(iter(LANG)),
            "format": True,
            "paste": True,
        }
        try:
            self.cfg.update(json.loads(read(HOME / "prefs.json", "{}")))
        except ValueError:
            pass
        if self.cfg["language"] not in LANG:
            self.cfg["language"] = next(iter(LANG))
        cmd("R")
        for staged in [HOME / "capture.pending"]:
            if staged.is_file() and staged.stat().st_size > 44:
                self.status.set("Recovered audio")
                cmd("I")
        self.show("Home")
        if not test:
            if MAC:
                try:
                    import AppKit as k

                    k.NSApplication.sharedApplication().setApplicationIconImage_(
                        k.NSImage.alloc().initWithContentsOfFile_(
                            str(BASE / "assets/boli.png")
                        )
                    )
                    self.glass = mac_pill()
                except Exception:
                    pass
            self.keys()
            r.after(30000, self.clock)
            r.protocol("WM_DELETE_WINDOW", self.close)
            r.after(30, self.poll)

    def clock(self):
        if self.scene != self.time_scene() and not self.busy and not self.rec:
            self.show(self.page)
        self.root.after(30000, self.clock)

    def time_scene(self):
        hour = datetime.now().hour
        return (
            "dawn"
            if 5 <= hour < 9
            else "day"
            if 9 <= hour < 17
            else "dusk"
            if 17 <= hour < 19
            else "night"
        )

    def keys(self):
        try:
            from pynput import keyboard as k

            def key(x, down):
                label = (
                    ALT
                    if x in (k.Key.alt_l, k.Key.alt_r, k.Key.alt)
                    else getattr(x, "name", "").upper()
                )
                if label in [self.cfg["key"], self.cfg["ne"], self.cfg["en"]]:
                    self.events.put(("alt", down, time.monotonic(), label))
                elif down:
                    self.events.put(("esc" if x == k.Key.esc else "combo",))

            self.listener = k.Listener(
                on_press=lambda x: key(x, True), on_release=lambda x: key(x, False)
            )
            self.listener.start()
        except Exception:
            self.status.set("Global shortcut unavailable. Use Record.")

    def poll(self):
        try:
            while not self.events.empty():
                kind, *a = self.events.get_nowait()
                if kind == "alt":
                    pressed, t, label = a
                    if self.busy:
                        continue
                    if pressed:
                        if self.down is None:
                            self.down = t
                            self.keyname = label
                            self.keylang = (
                                "I"
                                if label == self.cfg["ne"]
                                else "E"
                                if label == self.cfg["en"]
                                else None
                            )
                    elif self.down is not None:
                        length = t - self.down
                        self.down = None
                        if self.rec:
                            self.finish()
                        elif length < 0.28:
                            if self.lastkey == label and t - self.last < 0.45:
                                self.last = 0
                                self.start(True)
                            else:
                                self.last = t
                                self.lastkey = label
                elif kind == "combo":
                    if self.down is not None and self.held and self.rec:
                        self.finish(True)
                    self.down = None
                    self.last = 0
                elif kind == "esc" and self.rec:
                    now = time.monotonic()
                    if 0.09 < now - self.warn < 2:
                        self.finish(True)
                    elif now - self.warn >= 2:
                        self.warn = now
                        self.status.set("Press Esc again to cancel")
                        if self.pill:
                            self.pill.geometry("174x34")
                            self.pill.winfo_children()[0].configure(
                                text="Esc again to cancel"
                            )
                elif kind == "meeting":
                    self.selected = a[0]
                    self.page = "Meetings"
                elif kind == "done":
                    self.busy = False
                    d, t, auto, when = a
                    if auto and self.cfg["copy"]:
                        self.root.clipboard_clear()
                        self.root.clipboard_append(t)
                        self.root.update_idletasks()
                        self.status.set("Copied")
                        if (
                            self.cfg["paste"]
                            and time.monotonic() - when < 6
                            and not self.root.focus_displayof()
                        ):
                            self.root.after(160, self.paste)
                    else:
                        self.status.set("Transcript ready")
                    self.show(self.page)
                elif kind == "error":
                    self.busy = False
                    self.status.set(a[0])
                    self.show(self.page)
            if self.warn and self.rec and time.monotonic() - self.warn >= 2:
                self.warn = 0
                self.status.set("Listening")
                self.notify(self.auto)
            if (
                self.down
                and not self.rec
                and not self.busy
                and time.monotonic() - self.down > 0.2
            ):
                self.start(True, True)
        except Exception as ex:
            self.down = None
            self.status.set(str(ex))
        self.root.after(30 if self.down or self.rec or self.busy else 125, self.poll)

    def paste(self):
        if self.root.focus_displayof() or self.rec:
            return
        try:
            from pynput import keyboard as k

            ctl = k.Controller()
            with ctl.pressed(k.Key.cmd if MAC else k.Key.ctrl):
                ctl.tap("v")
        except Exception:
            self.status.set("Copied. Paste manually.")

    def notify(self, show):
        if self.glass:
            if show:
                self.glass.orderFrontRegardless()
            else:
                self.glass.orderOut_(None)
            return
        if self.pill:
            self.pill.destroy()
            self.pill = None
        if show:
            w = self.pill = tk.Toplevel(self.root)
            w.overrideredirect(True)
            w.attributes("-topmost", True)
            w.geometry(
                f"116x34+{w.winfo_screenwidth() // 2 - 58}+{w.winfo_screenheight() - 86}"
            )
            tk.Label(w, text="▏▃▅▂▇▃▅▂▏", bg="#211f23", fg="#ffae91").pack(
                fill="both", expand=True
            )

    def start(self, hot=False, hold=False):
        if self.busy:
            return
        if self.rec:
            self.finish()
            return
        try:
            import sounddevice as sd

            self.save()
            self.warn = 0
            self.held = hold
            self.auto = hot and not self.root.focus_displayof()
            self.to_note = self.page == "Notetaker" and not self.auto
            self.stream = (HOME / "capture.pending").open("wb")
            self.stream.write(bytes(44))
            self.stream.flush()

            def on_audio(data, *args):
                self.stream.write(bytes(data))

            self.rec = sd.RawInputStream(
                samplerate=16000, channels=1, dtype="int16", callback=on_audio
            )
            self.rec.start()
            self.notify(self.auto)
            self.status.set("Listening")
            self.show(self.page)
        except Exception as ex:
            if self.rec:
                self.rec.close()
            self.rec = None
            self.down = None
            if hasattr(self, "stream"):
                self.stream.close()
            self.status.set(str(ex))

    def finish(self, cancel=False):
        if not self.rec:
            return
        self.rec.stop()
        self.rec.close()
        self.rec = None
        self.stream.close()
        self.notify(False)
        self.held = False
        self.down = None
        if (HOME / "capture.pending").stat().st_size <= 44:
            self.status.set("No audio")
            self.show(self.page)
            return
        d = HOME / "history" / cmd("I")
        if self.to_note:
            self.selected = HOME / "notes" / (cmd("N", text="Voice note\n") + ".txt")
            write(d / "draft", self.selected.name)
        if cancel:
            write(d / "status", "Cancelled")
            self.status.set("Audio saved")
            self.show(self.page)
        else:
            self.transcribe(d, self.auto, self.keylang if self.auto else None)

    def transcribe(
        self, d, auto=False, lang=None, upload=False, meeting=False, attach=None
    ):
        if self.rec or self.busy:
            return
        self.save()
        self.busy = True
        self.status.set("Transcribing…")
        self.show(self.page)
        key = lang or LANG[self.cfg["language"]]
        when = time.monotonic()

        def run():
            path = None
            try:
                path = imported(d) if upload else d
                if meeting:
                    note = attach or HOME / "notes" / (
                        cmd("N", text=d.stem + "\n") + ".txt"
                    )
                    write(note.with_suffix(".meeting"), "recording")
                    write(path / "draft", note.name)
                    self.events.put(("meeting", note))
                t = self.asr.transcribe(path, key, self.cfg["format"])
                draft = read(path / "draft")
                if draft and Path(draft).name == draft:
                    p = HOME / "notes" / draft
                    if p.exists():
                        old = read(p)
                        write(
                            p,
                            (" ".join(t.split()[:6]) if old == "Voice note\n" else old)
                            + "\n"
                            + t,
                        )
                        (path / "draft").unlink()
                self.events.put(("done", path, t, auto, when))
            except Exception as e:
                if path:
                    write(path / "status", "Failed")
                self.events.put(("error", str(e)))

        threading.Thread(target=run, daemon=True).start()

    def pick(self, attach=None):
        if self.rec or self.busy:
            return
        p = filedialog.askopenfilename(title="Import audio, video or calendar")
        if not p:
            return
        p = Path(p)
        if p.suffix.lower() == ".ics":
            if p.stat().st_size > 4000000:
                self.status.set("Choose a smaller calendar")
                return
            for event in reversed(cmd("C", text=read(p)).split("\x1e")):
                if not event:
                    continue
                self.selected = HOME / "notes" / (cmd("N", text=event) + ".txt")
                write(self.selected.with_suffix(".meeting"), "calendar")
            self.show("Meetings")
        else:
            self.transcribe(
                p,
                upload=True,
                meeting=self.page == "Meetings"
                or p.suffix.lower() in (".mp4", ".mkv", ".mov", ".webm"),
                attach=attach,
            )

    def close(self):
        if self.busy:
            self.status.set("Finishing transcription…")
            return
        if self.rec:
            self.finish(True)
        self.save()
        self.asr.stop()
        if self.listener:
            self.listener.stop()
        self.root.destroy()

    def box(self, parent, side="top", fill="x", grow=False, pad=0, bg=None):
        f = tk.Frame(parent, bg=bg or parent["bg"])
        f.pack(side=side, fill=fill, expand=grow, padx=pad, pady=3)
        return f

    def text(self, parent, txt, size=11, muted=False, side="top", bold=False):
        w = tk.Label(
            parent,
            text=txt,
            fg=self.sub if muted else self.ink,
            bg=parent["bg"],
            font=(self.font, size, "bold" if bold else "normal"),
            justify="left",
            anchor="w",
        )
        w.pack(side=side, fill="x", pady=4)
        return w

    def btn(self, parent, title, fn, side="right"):
        w = ttk.Button(parent, text=title, command=fn)
        w.pack(side=side, padx=3, pady=3)
        return w

    def show(self, page):
        self.save()
        self.edit = None
        if page != self.page:
            self.offset = 0
        self.page = page
        from PIL import Image

        if self.scene != self.time_scene():
            self.scene = self.time_scene()
            self.image = Image.open(BASE / "assets" / (self.scene + ".png"))
        dark = self.cfg["theme"] == "Dark"
        self.bg, self.card, self.ink, self.sub = (
            ("#19191b", "#242427", "#fdf9f3", "#bcb9bf")
            if dark
            else ("#ffffff", "#f2f1ef", "#201f22", "#62626a")
        )
        if dark:
            self.bg, self.card, self.sub = "#070707", "#141414", "#aaa9a5"
        r = self.root
        for w in r.winfo_children():
            if not isinstance(w, tk.Toplevel):
                w.destroy()
        r.configure(bg=self.bg)
        side = self.box(r, "left", "y", bg=self.card)
        nav = self.box(side, pad=14)
        brand = self.box(nav)
        tk.Label(brand, image=self.icon, bg=self.card).pack(side="left", padx=3)

        for p in self.pages:
            b = tk.Label(
                nav,
                text=p,
                font=(self.font, 11, "bold" if p == page else "normal"),
                fg=self.ink,
                bg=self.bg if p == page else self.card,
                padx=15,
                pady=10,
                width=13,
                anchor="w",
                cursor="hand2",
            )
            b.pack(fill="x", pady=2)
            b.bind("<Button-1>", lambda e, x=p: self.show(x))
        main = self.box(r, "left", "both", True, 26)
        head = self.box(main)
        self.text(
            head, "Welcome back" if page == "Home" else page, 18, side="left", bold=True
        )
        if not self.busy:
            if self.rec or page in ["Home", "Notetaker"]:
                self.btn(head, "Stop" if self.rec else "Record", self.start)
            if self.rec:
                self.btn(head, "Cancel", lambda: self.finish(True))
            elif page in ("Home", "Meetings"):
                self.btn(
                    head,
                    "Import meeting" if page == "Meetings" else "Import",
                    self.pick,
                )
            elif page == "Notetaker":
                self.btn(head, "New note", self.new_note)
        self.text(main, "", 10, True, side="bottom").configure(textvariable=self.status)
        getattr(self, page.lower())(main)

    def scroller(self, parent):
        f = self.box(parent, fill="both", grow=True)
        canvas = tk.Canvas(f, bg=self.bg, highlightthickness=0)
        bar = ttk.Scrollbar(f, orient="vertical", command=canvas.yview)
        bar.pack(side="right", fill="y")
        canvas.configure(yscrollcommand=bar.set)
        canvas.pack(fill="both", expand=True)
        inner = tk.Frame(canvas, bg=self.bg)
        win = canvas.create_window(0, 0, window=inner, anchor="nw")
        canvas.bind("<Configure>", lambda e: canvas.itemconfigure(win, width=e.width))
        inner.bind(
            "<Configure>", lambda e: canvas.configure(scrollregion=canvas.bbox("all"))
        )
        return inner

    def home(self, parent):
        from PIL import ImageTk

        banner = tk.Canvas(parent, height=105, bg=self.bg, highlightthickness=0)
        banner.pack(fill="x", pady=12)

        def draw(e):
            banner.delete("all")
            self.hero = ImageTk.PhotoImage(self.image.resize((e.width, 105)))
            banner.create_image(0, 0, anchor="nw", image=self.hero)
            banner.create_text(
                24,
                34,
                text=f"Hold {self.cfg['key']} to speak",
                anchor="w",
                font=("Georgia", 19),
                fill="white",
            )
            banner.create_text(
                24,
                71,
                text=f"Double-tap {self.cfg['key']} for hands-free dictation",
                anchor="w",
                font=(self.font, 10),
                fill="white",
            )

        banner.bind("<Configure>", draw)
        files = rows()
        self.activity(parent, files, True)
        self.text(parent, "RECENT DICTATIONS", 10, True, bold=True)
        items = self.scroller(parent)
        if len(files) > 20:
            bar = self.box(items)

            def move(n):
                self.offset += n
                self.show("Home")

            if len(files) > self.offset + 20:
                self.btn(bar, "Older", lambda: move(20))
            if self.offset:
                self.btn(bar, "Newer", lambda: move(-20))
        for d in files[self.offset : self.offset + 20]:
            head = self.box(items)
            self.text(
                head,
                datetime.fromtimestamp(int(d.name) / 1000).strftime("%d %b   %H:%M")
                + "    "
                + read(d / "status"),
                10,
                True,
                side="left",
            )
            t = read(d / "transcript.txt") or read(d / "partial.txt")
            if not self.busy and not self.rec:
                more = ttk.Menubutton(head, text="•••")
                menu = tk.Menu(more, tearoff=False)
                more.configure(menu=menu)
                more.pack(side="right")
                for name, op in [
                    ("Save as note", lambda v=t: self.new_note(v)),
                    ("Retry", lambda x=d: self.transcribe(x)),
                    ("Retry in Nepali", lambda x=d: self.transcribe(x, lang="I")),
                    ("Retry in English", lambda x=d: self.transcribe(x, lang="E")),
                    ("Delete", lambda x=d: self.delete(x)),
                ]:
                    menu.add_command(label=name, command=op)
                if (d / "previous.txt").exists():
                    menu.add_command(
                        label="Restore previous text",
                        command=lambda x=d: (cmd("U", x.name), self.show("Home")),
                    )
                if t:
                    self.btn(head, "Copy", lambda v=t: self.copy(v))
                else:
                    self.btn(head, "Retry", lambda x=d: self.transcribe(x))
                self.btn(head, "Play", lambda x=d: self.play(x))
            self.text(items, t or "Audio saved").configure(wraplength=600)
            ttk.Separator(items).pack(fill="x", pady=10)

    def copy(self, t):
        self.root.clipboard_clear()
        self.root.clipboard_append(t)
        self.status.set("Copied")

    def play(self, d):
        import sounddevice as sd, numpy as np

        with wave.open(str(d / "audio.wav"), "rb") as f:
            sd.play(np.frombuffer(f.readframes(f.getnframes()), dtype="<i2"), 16000)

    def delete(self, d):
        if messagebox.askyesno("Boli", "Delete this recording and transcript?"):
            cmd("D", d.name)
            self.show("Home")

    def insights(self, parent):
        entries = rows()
        words = secs = 0
        for d in entries:
            words += len(read(d / "transcript.txt").split())
            secs += ((d / "audio.wav").stat().st_size - 44) / 32000
        for name, value in [
            ("Recordings", len(entries)),
            ("Words", words),
            ("Audio time", f"{int(secs // 60)}:{int(secs % 60):02d}"),
            ("Words / min", round(words * 60 / secs) if secs else "—"),
        ]:
            row = self.box(parent, pad=4, bg=self.card)
            self.text(row, "  " + name, 13, side="left")
            self.text(row, str(value) + "  ", 18, side="right")
        self.activity(parent, entries, False)

    def inspect_recording(self, path):
        if not path.is_dir():
            self.show(self.page)
            return
        w = tk.Toplevel(self.root, bg=self.bg)
        w.title("Recording")
        w.geometry("620x400")
        head = self.box(w, pad=16)
        self.text(
            head,
            datetime.fromtimestamp(int(path.name) / 1000).strftime("%d %b   %H:%M"),
            12,
            side="left",
            bold=True,
        )
        value = read(path / "transcript.txt") or read(path / "partial.txt")
        if value:
            self.btn(head, "Copy", lambda: self.copy(value))
        self.btn(head, "Play", lambda: self.play(path))
        if not self.rec and not self.busy:
            self.btn(head, "Retry", lambda: (w.destroy(), self.transcribe(path)))
        text = tk.Text(
            w,
            wrap="word",
            bg=self.card,
            fg=self.ink,
            relief="flat",
            font=(self.font, 12),
            padx=14,
            pady=14,
        )
        text.pack(fill="both", expand=True, padx=16, pady=12)
        text.insert("1.0", value or "Audio saved. Retry to create a transcript.")
        text.configure(state="disabled")

    def activity(self, parent, entries, mini):
        data = []
        for d in reversed(entries[:10]):
            words = len(read(d / "transcript.txt").split())
            secs = max(1, round(((d / "audio.wav").stat().st_size - 44) / 32000))
            data.append((words, secs, round(60 * words / secs), d))
        if not data:
            return
        metric = 0
        selected = None
        if not mini:
            head = self.box(parent)
            self.text(head, "Activity", 12, side="left", bold=True)

            def change(i):
                nonlocal metric
                metric = i
                draw()

            for i, label in reversed(list(enumerate(("Words", "Seconds", "WPM")))):
                self.btn(head, label, lambda i=i: change(i))
        c = tk.Canvas(
            parent,
            bg=self.card,
            height=104 if mini else 188,
            highlightthickness=1,
            highlightbackground=self.card,
            highlightcolor=self.sub,
            takefocus=True,
            cursor="hand2",
        )
        c.pack(fill="x", pady=4)

        def draw(e=None):
            w, h = c.winfo_width(), c.winfo_height()
            c.delete("all")
            pts = []
            peak = max(1, max(row[metric] for row in data))
            for i, row in enumerate(data):
                pts.extend(
                    [(i + 0.5) * w / len(data), h - 35 - (h - 60) * row[metric] / peak]
                )
            if len(data) > 1:
                c.create_line(*pts, fill=self.sub, width=2, smooth=True)
            hint = f"{('Words', 'Seconds', 'WPM')[metric]}   ·   Last {len(data)}   ·   Select a point to open"
            for i, (x, y) in enumerate(zip(pts[::2], pts[1::2])):
                radius = 3
                if i == selected:
                    words, secs, pace, d = data[i]
                    hint = (
                        datetime.fromtimestamp(int(d.name) / 1000).strftime(
                            "%d %b  %H:%M"
                        )
                        + f"    ·    {words} words    ·    {secs}s    ·    {pace} wpm"
                    )
                    c.create_line(x, y, x, h - 28, fill=self.sub, dash=(3, 4))
                    radius = 6
                c.create_oval(
                    x - radius,
                    y - radius,
                    x + radius,
                    y + radius,
                    fill=self.ink,
                    outline="",
                )
                c.create_text(x, y - 13, text=data[i][metric], fill=self.ink)
            c.create_text(w / 2, h - 13, text=hint, fill=self.sub, font=(self.font, 10))

        def highlight(i):
            nonlocal selected
            if i != selected:
                selected = i
                draw()

        def index(e):
            return min(
                len(data) - 1, max(0, e.x * len(data) // max(1, c.winfo_width()))
            )

        def move(delta):
            highlight(((selected if selected is not None else -1) + delta) % len(data))

        c.bind("<Configure>", draw)
        c.bind("<Motion>", lambda e: highlight(index(e)))
        c.bind("<Leave>", lambda e: highlight(None))
        c.bind("<Button-1>", lambda e: self.inspect_recording(data[index(e)][3]))
        c.bind("<Left>", lambda e: move(-1))
        c.bind("<Right>", lambda e: move(1))
        c.bind(
            "<Return>",
            lambda e: self.inspect_recording(
                data[selected if selected is not None else -1][3]
            ),
        )

    def new_note(self, t=""):
        self.save()
        self.edit = None
        self.selected = (
            HOME
            / "notes"
            / (cmd("N", text=" ".join(t.split()[:6]) + "\n" + t) + ".txt")
        )
        self.show("Notetaker")

    def save(self):
        if self.edit_job:
            self.root.after_cancel(self.edit_job)
            self.edit_job = None
        if self.edit:
            d, title, body = self.edit
            s = title.get() + "\n" + body.get("1.0", "end-1c")
            if d.exists() and s != self.before:
                write(d, s)
                self.before = s

    def meetings(self, parent):
        self.notetaker(parent)

    def notetaker(self, parent):
        paths = sorted(
            (
                d
                for d in (HOME / "notes").glob("*.txt")
                if d.with_suffix(".meeting").exists() == (self.page == "Meetings")
            ),
            reverse=True,
        )
        if self.selected not in paths:
            self.selected = paths[0] if paths else None
        if not paths:
            self.text(
                parent,
                "Import a recording, video or .ics calendar."
                if self.page == "Meetings"
                else "Record or create a note.",
            )
            return
        left = self.box(parent, "left", "y")
        lst = tk.Listbox(
            left,
            width=20,
            bg=self.card,
            fg=self.ink,
            highlightthickness=0,
            relief="flat",
            font=(self.font, 11),
            exportselection=False,
        )
        lst.pack(fill="y", expand=True)
        for p in paths:
            lst.insert("end", read(p).partition("\n")[0] or "Untitled")
        lst.selection_set(paths.index(self.selected))

        def pick(_):
            if lst.curselection():
                self.save()
                self.selected = paths[lst.curselection()[0]]
                self.show(self.page)

        lst.bind("<<ListboxSelect>>", pick)
        right = self.box(parent, "left", "both", True, 12)
        head = self.box(right)
        title = ttk.Entry(head, font=(self.font, 14))
        title.pack(side="left", fill="x", expand=True)

        def delete():
            if messagebox.askyesno("Boli", "Delete this note?"):
                self.edit = None
                self.selected.unlink()
                self.selected.with_suffix(".meeting").unlink(missing_ok=True)
                self.show(self.page)

        if not self.busy:
            self.btn(head, "Delete", delete)
        if self.page == "Meetings" and not self.busy:
            self.btn(head, "Attach", lambda: self.pick(self.selected))
        for d in rows():
            if (
                read(d / "draft") == self.selected.name
                and not self.busy
                and not self.rec
            ):
                self.btn(head, "Retry", lambda x=d: self.transcribe(x))
        body = tk.Text(
            right,
            wrap="word",
            width=30,
            height=10,
            undo=True,
            padx=14,
            pady=14,
            bg=self.card,
            fg=self.ink,
            insertbackground=self.ink,
            relief="flat",
            font=(self.font, 12),
        )
        body.pack(fill="both", expand=True)
        self.before = read(self.selected)
        a, _, b = self.before.partition("\n")
        title.insert(0, a)
        body.insert("1.0", b)
        self.edit = (self.selected, title, body)

        def change(_):
            if self.edit_job:
                self.root.after_cancel(self.edit_job)
            self.edit_job = self.root.after(450, self.save)

        for w in (title, body):
            w.bind("<KeyRelease>", change)
        if self.busy:
            body.config(state="disabled")
            title.config(state="disabled")
            self.edit = None

    def settings(self, parent):
        area = self.scroller(parent)

        def update(k, v):
            if (
                k in ("key", "ne", "en")
                and v != "Off"
                and any(self.cfg[t] == v for t in ("key", "ne", "en") if t != k)
            ):
                self.status.set("That shortcut is already assigned.")
                self.show("Settings")
                return
            if k == "copy" and not v:
                self.cfg["paste"] = False
            if k == "paste" and v:
                self.cfg["copy"] = True
            self.cfg[k] = v
            write(HOME / "prefs.json", json.dumps(self.cfg))
            self.show("Settings")

        import webbrowser

        tabs = self.box(area)
        current = getattr(self, "settings_tab", "General")

        def select(tab):
            self.settings_tab = tab
            self.show("Settings")

        for tab in ("General", "Shortcuts", "History", "Recovery"):
            if current == tab:
                self.text(tabs, "  " + tab + "  ", 11, side="left", bold=True)
            else:
                self.btn(tabs, tab, lambda tab=tab: select(tab), "left")

        def group(title):
            content = self.box(self.box(area, bg=self.card), pad=18)
            self.text(content, title, 13, bold=True)
            return content

        trigger = [ALT, "F8", "F9", "F10", "F11", "F12"]
        controls = {}
        if current == "General":
            controls["language"] = group("Speech")
            controls["format"] = controls["copy"] = controls["paste"] = group("Writing")
            controls["theme"] = group("Appearance")
        elif current == "Shortcuts":
            controls["key"] = group("Hold to speak or double-tap for hands-free")
            controls["ne"] = controls["en"] = group("Language shortcuts")
        for k, name, options in [
            ("language", "Language", list(LANG)),
            ("theme", "Theme", ["Dark", "Light"]),
            ("format", "Auto-format text", [True, False]),
            ("copy", "Copy to clipboard", [True, False]),
            ("paste", "Paste into active app", [True, False]),
            ("key", "Dictation", trigger),
            ("ne", "नेपाली", ["Off"] + trigger),
            ("en", "English", ["Off"] + trigger),
        ]:
            if k not in controls:
                continue
            r = self.box(controls[k])
            self.text(r, name, 11, side="left")
            val = self.cfg[k]
            if type(val) == bool:
                self.btn(
                    r, "On" if val else "Off", lambda key=k, v=val: update(key, not v)
                )
            else:
                cb = ttk.Combobox(r, values=options, state="readonly", width=25)
                cb.set(val)
                cb.pack(side="right")
                cb.bind(
                    "<<ComboboxSelected>>", lambda e, key=k: update(key, e.widget.get())
                )
        if current == "General":
            self.btn(
                area,
                "Check for updates ↗",
                lambda: webbrowser.open(
                    "https://github.com/sudipbhatta12/Boli/releases/latest"
                ),
            )
            return
        if current == "Shortcuts":
            self.text(
                area, "Press Escape twice to cancel and keep the audio.", 10, True
            )
            return
        if current == "Recovery":
            self.recovery(group("Failed and cancelled"))
            return
        r = self.box(group("Recording history"))
        self.text(r, "Keep recordings", 11, side="left")
        options = [10, 25, 50, 100, 0]
        labels = ["Last 10", "Last 25", "Last 50", "Last 100", "Keep everything"]
        cb = ttk.Combobox(r, values=labels, state="readonly", width=25)
        cb.pack(side="right")
        limit = HOME / "history/limit"
        cb.current(options.index(int(read(limit, "10"))))

        def choose(e):
            n = options[cb.current()]
            if (
                not n
                or n >= len(rows())
                or messagebox.askyesno(
                    "History",
                    f"Keep only the last {n} recordings and delete older ones?",
                )
            ):
                write(limit, str(n))
                cmd("R")
            self.show("Settings")

        cb.bind("<<ComboboxSelected>>", choose)
        self.text(area, "Saved notes are kept separately.", 10, True)

    def recovery(self, area):
        failed = [
            d
            for d in rows()
            if read(d / "status")
            in (
                "Failed",
                "Interrupted",
                "Cancelled",
                "Imported",
                "Partial",
                "No speech",
            )
        ]
        if not failed:
            self.text(area, "Nothing to recover", 10, True)
        for d in failed:
            r = self.box(area)
            self.text(
                r,
                datetime.fromtimestamp(int(d.name) / 1000).strftime("%d %b   %H:%M")
                + "   "
                + read(d / "status"),
                10,
                True,
                side="left",
            )
            self.btn(r, "Retry", lambda x=d: self.transcribe(x))
            self.btn(r, "Play", lambda x=d: self.play(x))


if __name__ == "__main__":
    import multiprocessing as mp

    mp.freeze_support()
    App().root.mainloop()
