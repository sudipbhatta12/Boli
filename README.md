# बोली · Boli

Local Nepali and English voice typing, meeting transcripts and notes. The Linux app is a Rust/GTK desktop client. Windows and macOS use the same Rust speech, formatting and history core through a Python/Tk desktop client. The portable client also runs on Linux.

![Boli Home with fictional recordings](docs/night.png)

## Use

- Hold Alt to dictate. Release it to finish. Double-tap for hands-free recording and tap once to finish. On macOS use Option. Press Escape twice within two seconds to cancel and keep the audio.
- Use **Settings → Shortcuts** on GNOME to choose another trigger or assign different keys to English and Nepali. Shortcut dictation can copy and paste into the active app. Some protected or inaccessible fields require a manual paste.
- **Auto** detects English and Nepali. Choose Nepali for Devanagari, English for English only, or the mixed model for frequent code-switching. A recording’s menu can retry in either language or restore the previous transcript. Automatic formatting handles explicit paragraphs, spoken list markers and punctuation. Check names and incomplete sentences.
- **Notetaker** saves text independently of recorded audio. **Meetings** accepts local media and creates editable notes from event titles and start times in .ics files. Attach a recording to a calendar note to append its transcript. Calendar import handles basic events, without recurrence expansion or calendar sync.
- **Settings → Failed recordings** offers playback and retry. History keeps the last 10 attempts by default, including cancellations. Choose 25, 50, 100 or unlimited in History. Unlimited storage can fill your disk. A mono recording takes about 115 MB per hour. Keep a separate backup of important recordings.
- **Insights** summarizes retained history. Script counts describe the text, not speaker identity. The local clock selects dawn from 05:00, day from 09:00, dusk from 17:00 and night from 19:00. The handwritten accent uses Kalam when installed.

## Portable desktop

Use Python 3.12 with Tk, a recent Rust toolchain and a system audio backend. On Windows, install the MSVC build tools if building the library locally. On Linux install Tk, PortAudio and a desktop session. Give the app microphone access and, on macOS, Accessibility and Input Monitoring permission for global shortcuts. The portable hotkey listener works best on X11, macOS and Windows.

From a virtual environment in this directory run the following. A build artifact that already contains the matching Python 3.12 library can skip the first command.

```sh
python build.py
python -m pip install -r requirements.txt
python models.py
python desktop.py
```

Add `--mixed` to the model download for NepTrans. The default compact setup uses the Whisper detector, IndicConformer, Shruti and a Whisper CPU fallback. Models are downloaded from pinned Hugging Face revisions. The portable desktop uses the OS clipboard, microphone and file chooser. The macOS listening panel requests native glass on supported systems. The portable interface and Linux dashboard have different layouts. Build artifacts are unsigned and require the matching Python runtime.

## Ubuntu GNOME

For a fresh native installation on x86-64 use `./install-linux.sh` with Python 3.12, venv, shared libpython, recent rustc, GTK 3, Ayatana AppIndicator, XWayland, GNOME, PipeWire tools, FFmpeg and a systemd user session. Optional `--cuda --mixed` installs NVIDIA CUDA 12 runtime packages in the app directory and downloads additional English, Nepali and mixed-language weights. Use a compatible NVIDIA driver. Hardware acceleration depends on available video memory. Mode changes and cold starts can add latency. Disable **Keep models ready** to free the worker when idle. A session lock releases the worker.

The native listener uses a non-grabbing event mask on the built-in i8042 keyboard. It requires read access to that device. Other keyboards may need a different path in `native/keys.rs`. Automatic paste requires a working ydotool daemon with a private socket at `$XDG_RUNTIME_DIR/.ydotool_socket`. No elevated privileges are needed by the app. Use the desktop launcher or `~/.local/bin/boli --status`. The live client streams chunks to one inference worker and keeps partial transcripts on disk. It favors quiet boundaries and preserves sample order. Individual files must fit a 32-bit PCM WAV header. Overlapping speech can be missed and there is no speaker diarization.

## Local data and testing

After setup, inference runs locally. The audio, transcript and notes directories contain plaintext. Clipboard history is managed by your OS. The native app stores data under `~/.local/share/boli`. Portable profiles use `%LOCALAPPDATA%/Boli`, `~/Library/Application Support/Boli Desktop` or `~/.local/share/Boli Desktop`. Set `BOLI_HOME` and `BOLI_MODELS` before starting a portable instance to use different directories.

`python tests.py` tests the portable Rust bridge with an isolated temporary profile. Add `--ui` in a desktop session with Pillow installed. Linux GTK integration tests in `native/tests.rs` require an isolated sandbox-test folder and local audio fixtures. Never point test builds at a live profile. See [stress test observations](docs/validation.md).

Model and runtime licenses apply independently. The repository contains source and artwork. It excludes model weights, user recordings, notes, account details and reference applications.
