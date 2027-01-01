# Validation notes

Public test data came from the English (US) and Nepali development and test splits of [Google FLEURS](https://huggingface.co/datasets/google/fleurs), revision 70bb2e84b976b7e960aa89f1c648e09c59f894dd. All four SHA-256 values matched the dataset manifest. Archive inspection read all 2,072 WAV files in 1,075,064,886 compressed bytes.

The CPU endurance run processed 11,122 seconds in 522 recognition chunks before it was stopped to free the machine for interactive use. It produced no empty responses or worker errors in that subset. These results measure throughput and reliability on the earlier recognition path. They do not imply perfect text or a maximum supported meeting duration.

Two pairs of public English recordings were mixed with different overlap ratios. In the 52-word case, speaker turns gave 52 words with three word edits. Full overlap gave 19 words and 35 edits against the concatenated reference. A sequential mixed-language example initially lost the quiet English speaker. Separating near-silent gaps and lifting very quiet audio recovered both languages. Simultaneous speakers remain a limitation.

The Linux regression suite includes an 80-minute synthetic PCM stream, comparison of capture and replay chunk boundaries, 128 retained items in unlimited mode, interrupted WAV recovery, configurable shortcuts, calendar parsing, spoken lists, and all four local-time theme boundaries. A separate GTK test exercises fixture microphone input, double Escape, recovery, playback, note saving, calendar attachment, video import and keyboard paste into an isolated X display. X keyboard simulation does not validate every Wayland client.

On an RTX 3050 Laptop GPU, warmed IndicConformer recognition of eight public read-speech clips (5.7 to 17.2 seconds) took 0.13 to 0.24 seconds each with the language fixed. Startup, automatic detection, file decoding, formatting and paste add time. Mixed-language and accented speech still need review.


## Boli v0.1.0 desktop release

[The release build](https://github.com/sudipbhatta12/Boli/actions/runs/53175521853) compiled the Rust library and tested the portable app on Linux x64, Windows x64 and macOS arm64. Each job exercised the GUI, tested the extracted Python package and launched the bundled executable in verification mode. A separate Linux run loaded both English and Nepali test audio after downloading the default model set into a fresh directory. One frozen Linux test logged a multiprocessing warning about a semaphore at process shutdown after both transcripts succeeded.

The native Linux client also passed a separate worker reuse and idle exit test. A pointer test in a virtual X display selected two different recording IDs from Home and Insights and verified a segment click on the script ring. Real Windows and Mac microphone access, global shortcuts and automatic paste still need hands-on device testing. The bundled builds are unsigned or ad hoc signed and the Mac build is not notarized.

[Resource and accuracy audit](performance.md) · [Download Boli](https://github.com/sudipbhatta12/Boli/releases/tag/v0.1.0)
