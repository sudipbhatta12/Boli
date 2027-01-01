<div align="center">
<img src="assets/boli.png" width="84" alt="बोली">

# Boli · Nepali and English voice typing

**Speak into any text field, take notes and transcribe meetings on your computer.**

नेपाली वा अङ्ग्रेजीमा बोल्नुहोस्। बोलीले तपाईंको कम्प्युटरमै आवाजलाई अक्षरमा बदल्छ।

[Download for Windows, macOS or Linux](https://github.com/sudipbhatta12/Boli/releases/latest) · [Installation](docs/install.md) · [Screenshots](docs/gallery.md) · [Performance](docs/performance.md) · [Models](#speech-models)
</div>

![Nepali voice typing on Linux with the sunrise theme and bilingual history](docs/dawn-light.png)

**Hold Alt, speak, then release.** On a Mac use Option. Double-tap for hands-free typing. The first launch downloads the speech models. After that, speech recognition works offline without an account or API key.

## Get started

| Computer | Download Boli v0.1.0 | Open after extracting |
|---|---|---|
| [Windows on x64](docs/install.md#windows) | [127 MB · ZIP](https://github.com/sudipbhatta12/Boli/releases/download/v0.1.0/Boli-Windows-x86_64-app.zip) | Boli.exe |
| [Mac with Apple silicon](docs/install.md#macos) | [91 MB · ZIP](https://github.com/sudipbhatta12/Boli/releases/download/v0.1.0/Boli-macOS-arm64-app.zip) | Boli.app |
| [Linux on x64](docs/install.md#linux) | [158 MB · tar.gz](https://github.com/sudipbhatta12/Boli/releases/download/v0.1.0/Boli-Linux-x86_64-app.tar.gz) | Boli |
| [Ubuntu GNOME native dashboard](docs/install.md#native-ubuntu-gnome) | [Source ZIP](https://github.com/sudipbhatta12/Boli/archive/refs/tags/v0.1.0.zip) | install-linux.sh |

The first three downloads bundle the desktop runtime. [Verify checksums](docs/install.md#verify-the-archive) before opening the app. The [smaller packages](https://github.com/sudipbhatta12/Boli/releases/tag/v0.1.0) require Python 3.12. The screenshots on this page show the native GNOME edition. The portable app uses the same Rust speech, formatting and history core with a Python/Tk interface. [See the differences](docs/install.md#which-edition).

**Want help installing?** Paste this into a local AI assistant that has permission to install software.

> Help me install Boli for offline Nepali and English voice typing. Read https://github.com/sudipbhatta12/Boli/blob/main/docs/install.md, identify my operating system and processor, and use the matching official release. Check its SHA-256 against the release checksums. Preserve any existing recordings, notes and settings. Guide me through microphone access and the first model download. Ask before changing system permissions. Test English and Nepali dictation in a blank note. Keep my recordings local.

## From a thought to a transcript

| Voice notes | Meeting recordings |
|---|---|
| ![A Nepali note with a numbered list](docs/notes.png) | ![English and Nepali meeting transcript](docs/meetings-light.png) |
| Speak a list or edit a saved note. Notes survive history cleanup. | Import local audio or video. Attach recordings to meeting notes or import basic events from an .ics calendar. |

| Activity | Recovery |
|---|---|
| ![Interactive word chart and script breakdown](docs/insights-light.png) | ![Retry a cancelled recording in Nepali or English](docs/recovery.png) |
| Hover over the chart on Home or Insights. Select a point to open the recording. In GNOME, select a script to filter activity. | Press Escape twice to cancel. The retained audio can be played or transcribed again under Settings → Recovery. |

### One keyboard, two languages

- **Auto** listens for Nepali and English. For a short phrase or a difficult accent, set a language in Settings or retry from the recording menu.
- Assign a different shortcut to each language. Turn on clipboard copying and automatic paste to type into another app. Some fields require manual paste.
- By default, Boli keeps the latest 10 recordings, including cancelled attempts. Choose 25, 50, 100 or unlimited. Audio uses about 115 MB per hour. Back up important notes and recordings.
- Recognition can miss words, particularly with names, overlapping voices or rapid language changes. Review important transcripts. Boli does not label speakers.

### From sunrise to moonlight

| Sunrise | Daylight |
|---|---|
| ![Sunrise in the Himalayas](docs/dawn.png) | ![Daylight scene](docs/day-light.png) |
| **Sunset** | **Moonlight** |
| ![Evening voice typing](docs/dusk.png) | ![Night voice typing](docs/night.png) |

[Explore all 22 screenshots](docs/gallery.md) · [Configure shortcuts](docs/shortcuts.png) · [Choose an appearance](docs/settings-light.png)

## System resources

On one Ubuntu laptop, the optimized native background app settled at **11 MiB PSS** and averaged **0.0045% of one CPU core** during a 70-second idle sample. It releases the speech process after 30 seconds by default. A new dictation may take longer while models load. The portable client and other hardware have different footprints.

[Read the measurements, startup times and accuracy results](docs/performance.md) · [Stress tests](docs/validation.md)

## Speech models

The default setup downloads about **269 MB**. The app uses model files at specific revisions listed in [models.json](models.json). Each model has its own terms. The release archives contain the application and its runtime, with weights downloaded separately.

| Model | Role | Download |
|---|---|---:|
| [Whisper Tiny via faster-whisper](https://huggingface.co/Systran/faster-whisper-tiny) | Language detection and portable English recognition | 78 MB |
| [AI4Bharat IndicConformer Nepali ONNX](https://huggingface.co/OpenVoiceOS-Model-Exports/ai4bharat-indicconformer-ne-onnx) | Nepali speech to Devanagari | 138 MB CPU |
| [Shruti ONNX](https://huggingface.co/udgamlabs/Shruti-ONNX) | Compact Nepali option and mixed-speech checks | 53 MB |
| [NepTrans v4 CT2](https://huggingface.co/DontHash/neptrans-v4-ct2) | Optional mixed Nepali and English recognition | 1.56 GB |
| [Whisper Small English](https://huggingface.co/Systran/faster-whisper-small.en) | Optional NVIDIA English recognition | 486 MB |
| [IndicConformer GPU weights](https://huggingface.co/OpenVoiceOS-Model-Exports/ai4bharat-indicconformer-ne-onnx) | Optional NVIDIA Nepali recognition | 482 MB |

## Privacy and development

Boli stores audio, notes and transcripts as local plaintext. Clipboard history follows your OS settings. Initial setup contacts Hugging Face. **Check for updates** opens the official release page in your browser. Boli does not silently update itself.

[Build from source, locate data or update](docs/install.md) · [Report a bug](https://github.com/sudipbhatta12/Boli/issues)

When reporting a problem, include the OS, edition, language setting and steps to reproduce. Please leave personal audio and transcripts out of public issues.
