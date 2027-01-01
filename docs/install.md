# Install Boli

[Downloads and checksums](https://github.com/sudipbhatta12/Boli/releases/latest) · [Screenshots](gallery.md) · [Resource use](performance.md)

## Which edition?

| | Bundled desktop | Native GNOME |
|---|---|---|
| Systems | Windows x64, Apple silicon Mac, Linux x64 | Ubuntu GNOME x64 |
| Interface | Python/Tk with the Rust core | GTK with the Rust core |
| Setup | Extract and open the app | Build with the Linux installer |
| Shared tools | English and Nepali, notes, meetings, recovery, history, interactive activity charts | Same tools plus the dashboard shown in the gallery, script filters, login service and optional NVIDIA models |

Download an archive with **-app** in the name. Keep the extracted folder together. The first launch needs internet for up to 269 MB of speech models. No Rust toolchain or Python installation is required for these bundles. They are community builds without verified publisher signatures or Apple notarization. Check the download source and checksum. Follow your device’s security policy.

## Windows

1. On an x64 PC download **Boli-Windows-x86_64-app.zip**. Right-click it and choose **Extract All**. Open the extracted folder.
2. Open **Boli.exe** and select **Download and open Boli**. Leave the window open while the models download.
3. Allow microphone access for desktop apps in Windows privacy settings. Choose **Record**, say “Please send the notes”, then stop.
4. Open Notepad. Place the cursor in a blank document. Hold **Alt**, say “आज मौसम राम्रो छ”, then release. If you use a different trigger, use the key shown in Home.

## macOS

1. From **About This Mac**, check that your Mac has an Apple chip. Download **Boli-macOS-arm64-app.zip**. Double-click to extract and move **Boli.app** to Applications.
2. Open Boli and choose **Download and open Boli**. If the OS prevents an unverified app from opening, use the source instructions below or ask your administrator.
3. Allow Microphone access. For global shortcuts and automatic paste, allow Accessibility and Input Monitoring for Boli under **System Settings → Privacy & Security**. Reopen Boli after changing permissions.
4. Test **Record**. Then put the cursor in TextEdit and hold **Option** to dictate. Release to finish. Double-tap Option for hands-free dictation.

## Linux

1. Download **Boli-Linux-x86_64-app.tar.gz** on an x64 desktop. Use your file manager’s **Extract Here** action.
2. Open the extracted **Boli** folder and launch **Boli**. From a terminal inside that folder, run `./Boli`. If the audio backend is missing, install your distribution’s PortAudio runtime. On Ubuntu it is `libportaudio2`.
3. Select **Download and open Boli**. Confirm that the right microphone is selected in system sound settings.
4. Test **Record**. Global hotkeys in the portable app work best on X11. If Wayland blocks a shortcut or paste, use Record and Copy, or use the native GNOME edition below.

## First dictation and troubleshooting

- Start with a blank document. In **Settings → General**, select Auto or fix the language to Nepali or English. A fixed language can help with short phrases.
- Use **Settings → Shortcuts** to assign another key if Alt or Option conflicts with an app. Enable clipboard copying and automatic paste for direct insertion. Some applications require manual paste.
- Press Escape twice within two seconds to cancel. Check **Settings → Recovery** before recording again. Retry while the audio is still retained. Saving an important transcript as a note keeps it independent of audio rotation.
- To transcribe a meeting, select **Meetings → Import meeting** and choose a local audio or video file. Check names and any overlapping speech. Calendar import reads basic events without recurrence expansion or live sync.
- A failed model download can be retried. Completed files are reused. If a file is corrupt, close Boli and move the affected model folder aside, then reopen the bundled app.
- For a first dictation after 30 seconds of inactivity allow extra time for model loading. [See measured performance](performance.md).

## Update or remove

**Settings → General → Check for updates** opens [GitHub Releases](https://github.com/sudipbhatta12/Boli/releases/latest). There is no automatic background download. Finish recording and quit Boli before replacing the app. Back up your profile first. Extract the new package into a fresh folder. Use the same edition and account to keep your history. Do not merge two versions’ runtime folders.

| Edition | Profile containing private audio, notes and text |
|---|---|
| Windows | `%LOCALAPPDATA%\Boli` |
| Mac | `~/Library/Application Support/Boli Desktop` |
| Portable Linux | `~/.local/share/Boli Desktop` |
| Native GNOME | `~/.local/share/boli` |

To remove a portable installation, quit Boli and remove the application folder. The profile remains. Native GNOME installs its binaries and private data in the same directory. Disable its service with `systemctl --user disable --now boli-login.service` before managing those files. Keep recordings, history and notes backed up. Portable users may set `BOLI_HOME` and `BOLI_MODELS` before starting.

## Verify the archive

Compare the output with **SHA256SUMS.txt** in the same release. Run the appropriate command in the download directory.

| System | Command |
|---|---|
| PowerShell | `Get-FileHash .\Boli-Windows-x86_64-app.zip -Algorithm SHA256` |
| Terminal on Mac | `shasum -a 256 Boli-macOS-arm64-app.zip` |
| Linux shell | `sha256sum Boli-Linux-x86_64-app.tar.gz` |

## Smaller Python packages

The smaller archives without **-app** include a compiled Rust library. Install 64-bit Python 3.12 with Tk. On Linux add PortAudio and Python venv support. Extract the package into a writable directory. Run **Start Boli.cmd** on Windows, or **Start Boli.command** on macOS or Linux. You can also run `python3.12 setup_boli.py` there. The launcher builds an isolated environment, installs dependencies, tests the core, downloads the models and opens the app.

## Build from source

Use a recent Rust toolchain, Python 3.12 with Tk, and the OS audio libraries. Windows builds need MSVC build tools. Run the following in the source directory with a Python 3.12 virtual environment active.

```sh
python build.py
python -m pip install -r requirements.txt
python tests.py --ui
python models.py
python desktop.py
```

For optional mixed speech, run `python models.py --mixed` and restart. Run `python package_desktop.py` to create the small archive. The standalone build uses `python freeze.py` with PyInstaller 6.17 or later in the 6.x series. See [the tested build workflow](../.github/workflows/desktop.yml). Run UI tests in a desktop session. Native integration tests need their own sandbox-test directory and audio fixtures. Never point tests at a real profile.

## Native Ubuntu GNOME

This edition is intended for a fresh x86-64 install. You need Python 3.12 with venv and shared libpython, recent rustc, GTK 3, Ayatana AppIndicator, XWayland, GNOME, PipeWire tools, FFmpeg and a systemd user session. Install system dependencies through your distribution. From the extracted source directory choose **one** command.

```sh
bash install-linux.sh
```

For a compatible NVIDIA setup with CUDA 12 runtime packages, optional GPU weights and the mixed-language model, use the following instead.

```sh
bash install-linux.sh --cuda --mixed
```

The installer enables a per-user login service. Start from the desktop launcher and inspect status with `~/.local/bin/boli --status`. Disable **Keep models ready** for lower idle use. Turn it on for frequent dictation if you have available memory.

The masked native listener needs read access to the built-in i8042 keyboard. USB keyboards and different device paths may require a change in [keys.rs](../native/keys.rs). Automatic paste requires a working ydotool daemon with a private socket at `$XDG_RUNTIME_DIR/.ydotool_socket`. Use the app’s Record and Copy controls if either is unavailable. The app runs as your normal user.

The fresh installer stops if an existing native installation is detected. For source updates, preserve the entire profile, stop the user service after finishing dictation, rebuild with the same toolchain and environment, and update matching binaries and assets together. The portable update procedure is separate.
