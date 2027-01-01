# Resource use and transcription checks

[Install Boli](install.md) · [Test coverage](validation.md) · [Models](../README.md#speech-models)

## What stays running?

The native GNOME app waits on the shortcut device, desktop events and its local socket. It checks the microphone frequently only while recording. The default speech worker loads on demand and exits after 30 seconds of inactivity. Locking the session also releases the native worker. Enabling **Keep models ready** trades memory for a faster first result. The portable app releases its worker after 30 seconds and uses a slower UI timer when idle.

## Native Linux idle audit

Measured on Ubuntu 26.04.1 LTS with an Intel Core i5-12500H, 16 logical CPUs, about 15 GiB usable RAM and an NVIDIA GeForce RTX 3050 Laptop GPU. These are two observations on one machine. The old session had been used, while the optimized service was freshly started in the background. Opening the dashboard or loading fonts and images can increase the resident size.

| Measurement | Earlier service, models kept ready | Optimized background service |
|---|---:|---:|
| Mean CPU as a share of one core | 2.35% | 0.0045% |
| Proportional memory at end of sample | 1,526 MiB | 11 MiB |
| Frontend resident memory (RSS) | 89 MiB | 33 MiB |
| Speech worker proportional memory | 1,479 MiB | Worker exited |
| Service memory reported by cgroup | 1,214 MiB | 14 MiB |
| GPU memory in use across the entire device | 1,363 MiB | 90 MiB |

The service was sampled every five seconds for 70 seconds in each configuration. CPU comes from the change in cgroup CPU microseconds divided by elapsed time. Proportional set size (PSS) from /proc/PID/smaps_rollup apportions shared pages. RSS counts resident pages in each process. Cgroup memory uses different accounting, so these numbers should not be added together. GPU readings use the CUDA runtime and include other processes and the measuring context. They do not measure Boli alone.

To inspect a native installation, run these commands once after dictation and again after 35 seconds without speaking.

```sh
~/.local/bin/boli --status
systemctl --user show boli-login.service -p MemoryCurrent -p CPUUsageNSec -p MainPID
```

The idle status should show `worker=0` with model retention disabled. CPUUsageNSec is cumulative. Use the difference between two readings to calculate usage over that interval.

## Active speech and accuracy

The optimized local recognizer processed 16 public FLEURS test recordings in Auto mode, English first and Nepali second. Audio was converted to 16 kHz mono PCM. The following measurements include language detection and recognition after supplying the full clip. Live recording starts work while the microphone is open. Clipboard and UI time are excluded.

| Measurement | English | Nepali |
|---|---:|---:|
| Clips | 10 | 6 |
| Incorrect language routes | 0 | 0 |
| Reference words | 209 | 99 |
| Word edits | 12 | 19 |
| Word error rate | 5.7% | 19.2% |
| First clip, including loading | 4.02 s | 2.14 s |
| Median of subsequent clips | 0.43 s | 0.29 s |
| Worker PSS after this group | 952 MiB | 1,457 MiB |
| Device-wide GPU memory after group | 575 MiB | 1,501 MiB |

The Nepali group reused the running worker with English models already loaded. Memory readings are snapshots, not peaks. The test used NVIDIA weights. The CPU-only portable bundle uses a different English model. Windows, macOS and portable Linux memory and latency have not been profiled.

Word error rate counts substitutions, deletions and insertions divided by reference words. The comparison normalized Unicode, punctuation, case, and Nepali numerals. Spelling and word boundaries still count. The earlier and optimized versions had the same edit totals. This small read-speech sample cannot predict results for an individual accent, a live meeting or mixed-language dictation.

## Disk space

Default weights total about 269 MB. Optional CUDA weights add about 968 MB and NepTrans adds 1.56 GB. Runtime libraries and the app take additional space. The native recording format uses about 115 MB per hour before text and metadata. The default history retains ten recordings. Unlimited history needs ongoing disk space. Individual native recordings must fit a 32-bit WAV header.
