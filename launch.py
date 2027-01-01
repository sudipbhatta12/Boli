"""Entry point for the standalone desktop app and its packaged smoke test."""

import multiprocessing as mp
import os
import sys
import tempfile


def first_run():
    import tkinter as tk
    from tkinter import ttk, messagebox
    import queue, threading
    from models import install, complete

    if complete():
        return True
    window = tk.Tk()
    window.title("बोली · Boli")
    window.resizable(False, False)
    body = ttk.Frame(window, padding=28)
    body.pack()
    ttk.Label(
        body, text="Set up offline voice typing", font=("TkDefaultFont", 16, "bold")
    ).pack(anchor="w")
    ttk.Label(
        body,
        text="Download English and Nepali speech models from Hugging Face.\nUp to 269 MB. Your recordings stay on this computer.",
        justify="left",
    ).pack(anchor="w", pady=14)
    status = ttk.Label(body, text="Connect to the internet for this step.")
    status.pack(anchor="w")
    bar = ttk.Progressbar(body, length=400, mode="determinate")
    bar.pack(fill="x", pady=12)
    msgs = queue.Queue()
    done = False

    def download():
        try:
            install(progress=lambda received, total: msgs.put((received, total)))
            msgs.put(True)
        except Exception as e:
            msgs.put(str(e))

    def monitor():
        nonlocal done
        while not msgs.empty():
            val = msgs.get()
            if val is True:
                done = True
                window.destroy()
                return
            if isinstance(val, str):
                status.configure(
                    text="Setup paused. Check the connection and free disk space."
                )
                button.configure(text="Retry", state="normal")
                messagebox.showerror("Model download", val, parent=window)
                return
            n, total = val
            bar.configure(maximum=total, value=n)
            status.configure(text=f"{n / 1e6:.1f} of {total / 1e6:.1f} MB")
        window.after(120, monitor)

    def start():
        button.configure(state="disabled")
        threading.Thread(target=download, daemon=True).start()
        monitor()

    button = ttk.Button(body, text="Download and open Boli", command=start)
    button.pack(anchor="e")
    window.mainloop()
    return done


def verify():
    with tempfile.TemporaryDirectory() as profile:
        os.environ["BOLI_HOME"] = profile
        import av, sounddevice, faster_whisper, onnx_asr, shruti_onnx
        from desktop import App
        from engine import cmd
        from models import complete

        if len(sys.argv) == 5:
            from engine import Speech, imported

            assert complete()
            speech = Speech()
            try:
                for lang, file in zip(("I", "E"), sys.argv[3:]):
                    transcript = speech.transcribe(imported(file), lang)
                    assert transcript.strip()
                    print(lang, transcript, flush=True)
            finally:
                speech.stop()
        else:
            assert not complete()
        assert cmd("F", text="२ शब्द")
        app = App(test=True)
        for page in app.pages:
            app.show(page)
            app.root.update()
        app.root.destroy()
    if len(sys.argv) > 2:
        from pathlib import Path

        Path(sys.argv[2]).write_text("passed")


if __name__ == "__main__":
    mp.freeze_support()
    if "--verify" in sys.argv:
        verify()
    elif first_run():
        from desktop import App

        App().root.mainloop()
