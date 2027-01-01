//! Native GNOME dictation frontend. GTK, audio capture, history and shortcuts stay on
//! the main event loop. Only recognition runs out of process, through private pipes.
mod file_import;
mod format;
mod graph;
mod gtk;
mod history;
mod keys;
mod library;
mod meetings;
mod overlay;
mod panel;
mod preferences;
mod runtime;
use gtk::*;
use history::*;
use keys::{fcntl, Action, Keys};
use panel::*;
use preferences::*;
use runtime::{Audio, Runtime};
use std::{
    cell::{Cell, RefCell},
    env,
    fs::{self, File},
    io::{self, Read, Write},
    os::{
        fd::AsRawFd,
        unix::net::{UnixListener, UnixStream},
    },
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    sync::atomic::Ordering,
    time::{Duration, Instant},
};
extern "C" {
    fn umask(m: u32) -> u32;
    fn flock(fd: i32, op: i32) -> i32;
}
thread_local!(
    static CLIENT: Cell<W> = const { Cell::new(NIL) };
    static TIMER: Cell<u32> = const { Cell::new(0) };
    static KEY_WATCH: Cell<u32> = const { Cell::new(0) };
    static ACTIONS: RefCell<Vec<usize>> = const { RefCell::new(Vec::new()) };
);
fn push(a: usize) {
    ACTIONS.with(|q| q.borrow_mut().push(a));
    // GTK and D-Bus signals enqueue work without running app code reentrantly.
    CLIENT.with(|client| {
        if !client.get().is_null() {
            unsafe { schedule(client.get(), 1) }
        }
    });
}
const LOCK: usize = 20;
const UNLOCK: usize = 21;
const WAKE: usize = 22;
const UNIT: &str = "boli-login.service";
fn logged_in() -> bool {
    PathBuf::from(env::var_os("HOME").unwrap())
        .join(".config/systemd/user/gnome-session.target.wants")
        .join(UNIT)
        .exists()
}
fn locked() -> bool {
    Command::new("gdbus")
        .args([
            "call",
            "--session",
            "--dest",
            "org.gnome.ScreenSaver",
            "--object-path",
            "/org/gnome/ScreenSaver",
            "--method",
            "org.gnome.ScreenSaver.GetActive",
            "--timeout",
            "2",
        ])
        .output()
        .map(|o| !String::from_utf8_lossy(&o.stdout).contains("false"))
        .unwrap_or(true)
}
unsafe extern "C" fn changed(_: W, _: S, _: S, _: S, _: S, v: W, d: W) {
    let x = g_variant_get_child_value(v, 0);
    let active = g_variant_get_boolean(x);
    g_variant_unref(x);
    push(if active != 0 { LOCK } else { d as usize })
}
unsafe fn listen() {
    for (kind, sender, path, interface, event, action) in [
        (
            2,
            c"org.gnome.ScreenSaver",
            c"/org/gnome/ScreenSaver",
            c"org.gnome.ScreenSaver",
            c"ActiveChanged",
            UNLOCK,
        ),
        (
            1,
            c"org.freedesktop.login1",
            c"/org/freedesktop/login1",
            c"org.freedesktop.login1.Manager",
            c"PrepareForSleep",
            WAKE,
        ),
    ] {
        let bus = g_bus_get_sync(kind, NIL, NIL);
        if !bus.is_null() {
            g_dbus_connection_signal_subscribe(
                bus,
                sender.as_ptr(),
                interface.as_ptr(),
                event.as_ptr(),
                path.as_ptr(),
                std::ptr::null(),
                0,
                changed as W,
                action as W,
                NIL,
            );
        }
    }
}
struct App {
    root: PathBuf,
    history: History,
    rt: Runtime,
    panel: Panel,
    bubble: W,
    keys: Keys,
    server: UnixListener,
    mic: Option<Child>,
    file: Option<File>,
    play: Option<(u64, Child)>,
    audio: Audio,
    mode: u8,
    lang: u8,
    paste: bool,
    manual: bool,
    locked: bool,
    job: u64,
    idx: usize,
    level: f64,
    ended: Instant,
    started: Instant,
    paste_at: Option<Instant>,
    last_tick: Instant,
    last_lock: Instant,
    confirm_time: Instant,
}
impl App {
    unsafe fn refresh(&mut self) {
        let total = if self.panel.page == PANEL && self.panel.tab == RECOVERY {
            self.history.rows.iter().filter(|e| e.failed()).count()
        } else {
            self.history.rows.len()
        };
        if self.panel.offset >= total {
            self.panel.offset = total.saturating_sub(1) / PAGE_SIZE * PAGE_SIZE;
        }
        self.panel.refresh(
            &self.history,
            self.mode,
            self.lang,
            self.paste,
            logged_in(),
            self.play.as_ref().map(|x| x.0).unwrap_or(0),
        );
    }
    unsafe fn mode(&mut self, m: u8) {
        self.panel.escape = None;
        self.mode = m;
        if m == 0 {
            self.panel.recording_note = false;
        }
        overlay::show(
            self.bubble,
            if m == 4 || self.manual || self.panel.recording_note {
                0
            } else {
                m
            },
        );
        if gtk_widget_get_visible(self.panel.win) != 0 {
            self.refresh()
        }
    }
    fn silence(&mut self) {
        if let Some((_, mut p)) = self.play.take() {
            let _ = p.kill();
            let _ = p.wait();
        }
    }
    fn stop_mic(&mut self) {
        if let Some(mut child) = self.mic.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
    unsafe fn start(&mut self, m: u8, manual: bool) {
        if self.mode != 0 || self.locked {
            return;
        }
        self.paste_at = None;
        self.silence();
        self.panel.confirm = 0;
        self.panel.offset = 0;
        self.panel.detail = None;
        self.panel.recording_note =
            self.panel.page == NOTES && (manual || gtk_window_is_active(self.panel.win) != 0);
        self.manual = manual || self.panel.recording_note;
        self.idx = 0;
        self.job = now();
        self.started = Instant::now();
        let p = Command::new("pw-record")
            .args([
                "--raw",
                "--rate=16000",
                "--format=s16",
                "--channels=1",
                "--latency=40ms",
                "-",
            ])
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .stdin(Stdio::null())
            .spawn();
        if let Ok(mut rec) = p {
            if fcntl(rec.stdout.as_ref().unwrap().as_raw_fd(), 4, 2048) < 0 {
                let _ = rec.kill();
                let _ = rec.wait();
                self.panel.message("Microphone unavailable");
                notice("Microphone unavailable. Check your microphone in Sound settings.");
                return;
            }
            self.mic = Some(rec);
            self.audio = Audio::new(self.lang == b'A');
            self.level = 0.;
            self.rt.begin(self.job, self.lang);
            self.mode(m);
            self.panel.message("Listening");
        } else {
            self.panel.message("Could not open the microphone.");
            notice("Could not open the microphone.")
        }
    }
    fn capture(&mut self) -> io::Result<()> {
        let Some(p) = self.mic.as_mut() else {
            return Ok(());
        };
        let mut buf = [0; 8192];
        for _ in 0..12 {
            let n = match p.stdout.as_mut().unwrap().read(&mut buf) {
                Ok(0) => return Err(io::Error::other("source ended")),
                Ok(n) => n,
                Err(e) if e.kind() == io::ErrorKind::WouldBlock => break,
                Err(e) => return Err(e),
            };
            let data = &buf[..n];
            if let Some(f) = self.file.as_mut() {
                f.write_all(data)?;
                self.history.rows[0].bytes += n as u64
            } else {
                self.file = Some(self.history.create(data)?);
                if self.panel.recording_note {
                    let e = &self.history.rows[0];
                    if let Ok(id) = library::create(&self.root, "Voice note\n") {
                        atomic(&e.dir.join("note-id"), &id.to_string())?;
                        atomic(&e.dir.join("pending-note"), "1")?;
                    }
                }
            }
            self.level = self.audio.push(self.job, &self.rt.tx, data);
        }
        Ok(())
    }
    unsafe fn end(&mut self, reason: &str) {
        if self.mode == 0 {
            return;
        }
        self.paste_at = None;
        if self.mode == 4 {
            self.stop_mic();
            let _ = fs::remove_file(self.root.join("import.pending"));
            self.mode(0);
            self.panel
                .message("Import cancelled. Original file unchanged.");
            return;
        }
        let recording = self.mode != 3;
        if recording {
            let _ = self.capture();
            self.stop_mic();
        }
        let has = if recording {
            self.file.take().is_some()
        } else {
            true
        };
        if !has {
            self.rt.cancel();
            self.mode(0);
            self.panel.message("No microphone audio received.");
            if !self.locked {
                notice("No microphone audio received. Check your input in Sound settings.");
            }
            return;
        }
        let row = &mut self.history.rows[self.idx];
        if recording {
            if row.repair().is_err() {
                row.status("Storage error");
                self.rt.cancel();
                self.mode(0);
                self.panel
                    .message("Could not finalize the recording. Check disk space.");
                return;
            }
        }
        if !reason.is_empty() {
            if self.panel.recording_note {
                if let Some(id) = row.note_id() {
                    self.panel.selected = id;
                    self.panel.page = if library::note(&self.root, id)
                        .with_extension("meeting")
                        .exists()
                    {
                        MEETINGS
                    } else {
                        NOTES
                    };
                }
            }
            row.recover_partial();
            row.status(reason);
            self.rt.cancel();
            self.audio = Audio::new(false);
            self.mode(0);
            if self.panel.warm && !self.locked {
                self.rt.prewarm();
            }
            self.panel
                .message("Audio kept in History. Select Retry to recover the text.");
            return;
        }
        row.status("Transcribing");
        self.started = Instant::now();
        self.ended = Instant::now();
        self.audio.flush(self.job, &self.rt.tx, true);
        self.mode(3);
        self.panel.message("Transcribing locally…")
    }
    unsafe fn retry(&mut self, i: usize) {
        self.retry_as(i, self.lang)
    }
    unsafe fn retry_as(&mut self, i: usize, language: u8) {
        if self.mode != 0 || i >= self.history.rows.len() {
            return;
        }
        self.silence();
        self.paste_at = None;
        let row = &mut self.history.rows[i];
        let Ok(mut f) = File::open(row.audio()) else {
            self.panel.message("The saved audio could not be opened.");
            return;
        };
        let mut header = [0; 44];
        if f.read_exact(&mut header).is_err() {
            self.panel.message("Invalid recording.");
            return;
        }
        self.manual = true;
        self.job = now();
        self.idx = i;
        self.ended = Instant::now();
        row.status("Transcribing");
        self.rt.begin(self.job, language);
        let id = self.job;
        let auto = language == b'A';
        let tx = self.rt.tx.clone();
        let active = self.rt.active.clone();
        std::thread::spawn(move || {
            let mut audio = Audio::new(auto);
            let mut a = [0; 1280];
            let mut pending = 0;
            while active.load(Ordering::SeqCst) == id {
                let Ok(n) = f.read(&mut a) else {
                    let _ = tx.send(runtime::Task::ReadError(id));
                    break;
                };
                pending += n;
                if pending >= 2_000_000 {
                    let (ack, wait) = std::sync::mpsc::sync_channel(1);
                    if tx.send(runtime::Task::Drain(ack)).is_err() || wait.recv().is_err() {
                        return;
                    }
                    pending = 0;
                }
                if n == 0 {
                    break;
                }
                audio.push(id, &tx, &a[..n]);
            }
            audio.flush(id, &tx, true);
        });
        self.mode(3);
        self.panel.message("Retrying the saved audio…")
    }
    unsafe fn answer(&mut self, a: runtime::Answer) {
        if !a.complete {
            if self.job == a.id && self.mode != 0 {
                if let Some(e) = self.history.rows.get(self.idx) {
                    let t = library::apply(&a.text, &self.panel.rules);
                    if atomic(&e.dir.join("partial.txt"), &t).is_ok() {
                        self.ended = Instant::now();
                        self.panel.message(&format!(
                            "{} words saved so far",
                            t.split_whitespace().count()
                        ));
                    }
                }
            }
            return;
        }
        if self.mode != 3 || self.job != a.id {
            return;
        }
        let e = &mut self.history.rows[self.idx];
        let mut show = false;
        let raw = library::apply(&a.text, &self.panel.rules);
        let output = if self.panel.structured {
            format::structure(&raw)
        } else {
            raw
        };
        let target = e.note_id().filter(|_| e.dir.join("pending-note").exists());
        if let Some(id) = target {
            if self.panel.recording_note {
                self.panel.selected = id;
                self.panel.page = if library::note(&self.root, id)
                    .with_extension("meeting")
                    .exists()
                {
                    MEETINGS
                } else {
                    NOTES
                };
            }
        }
        if a.failed && !output.is_empty() {
            let _ = atomic(&e.dir.join("partial.txt"), &output);
            if e.text.is_empty() {
                let _ = e.save(&output, "Partial");
            }
        }
        if a.failed || a.text.is_empty() {
            let state = if a.failed && !output.is_empty() {
                "Partial"
            } else if a.failed {
                "Failed"
            } else {
                "No speech"
            };
            e.recover_partial();
            e.status(state);
            self.panel
                .message("Audio saved. Retry transcription when ready.");
            show = true
        } else if e.save(&output, &a.engine).is_err() {
            self.panel
                .message("Could not save transcript. Audio retained.");
            show = true
        } else {
            let _ = fs::remove_file(e.dir.join("partial.txt"));
            if output != a.text {
                let _ = atomic(&e.dir.join("raw.txt"), &a.text);
            } else {
                let _ = fs::remove_file(e.dir.join("raw.txt"));
            }
            if let Some(id) = target {
                let saved = self.panel.save();
                let path = library::note(&self.root, id);
                if let Ok(old) = fs::read_to_string(&path) {
                    let t = if old == "Voice note\n" {
                        format!(
                            "{}\n{}",
                            output
                                .split_whitespace()
                                .take(6)
                                .collect::<Vec<_>>()
                                .join(" "),
                            output
                        )
                    } else {
                        format!("{}\n{}", old, output)
                    };
                    if saved && atomic(&path, &t).is_ok() {
                        let _ = fs::remove_file(e.dir.join("pending-note"));
                        self.panel.selected = id;
                        self.panel.page = if library::note(&self.root, id)
                            .with_extension("meeting")
                            .exists()
                        {
                            MEETINGS
                        } else {
                            NOTES
                        };
                    }
                }
            } else if self.panel.recording_note {
                self.panel.new_note(&output);
            }
            let mut msg = format!("{}   ·   {} words saved", a.engine, e.words());
            if !self.manual && !self.locked && self.panel.clip {
                clipboard(&e.text);
                if self.paste
                    && self.started.elapsed().as_secs_f32() < 8.0
                    && gtk_window_is_active(self.panel.win) == 0
                    && !a.engine.contains("Ratna")
                {
                    self.paste_at = Some(Instant::now() + Duration::from_millis(115));
                } else {
                    msg.push_str("   ·   Copied to clipboard");
                    if gtk_window_is_active(self.panel.win) == 0 {
                        notice("Copied · Ctrl+V to paste");
                    }
                }
            }
            if self.manual && gtk_widget_get_visible(self.panel.win) == 0 {
                notice("Transcript ready")
            }
            self.panel.message(&msg);
        }
        self.mode(0);
        if show && (!self.manual || gtk_widget_get_visible(self.panel.win) == 0) && !self.locked {
            notice("Audio saved · Retry in History")
        }
    }
    unsafe fn escape(&mut self) {
        if self.mode == 0 {
            return;
        }
        if let Some(t) = self.panel.escape {
            if t.elapsed() < Duration::from_millis(85) {
                return;
            }
            if t.elapsed() < Duration::from_secs(2) {
                self.action(CANCEL);
                return;
            }
        }
        self.panel.escape = Some(Instant::now());
        self.panel.message("Press Esc again to cancel");
        if !self.manual {
            overlay::show(self.bubble, 5);
        }
    }
    unsafe fn action(&mut self, a: usize) {
        if a == LOCAL_ESC {
            if !self.keys.ready() {
                self.escape();
            }
            return;
        }
        if (EN_RETRY..EN_RETRY + PAGE_SIZE).contains(&a) {
            self.retry_as(a - EN_RETRY + self.panel.offset, b'E');
            return;
        }
        if matches!(a, LOCK | QUIT | CLOSE) {
            if !self.panel.save() && a == CLOSE {
                return;
            }
        }
        if a == LOCK {
            self.locked = true;
            self.keys.reset();
            self.silence();
            self.paste_at = None;
            self.end("Interrupted");
            self.rt.cancel();
            gtk_widget_hide(self.panel.win);
            return;
        }
        if a == UNLOCK || a == WAKE {
            self.locked = a == WAKE && locked();
            if !self.locked && self.panel.warm && self.mode == 0 {
                self.rt.prewarm();
            }
            self.keys.reset();
            return;
        }
        if a == QUIT {
            self.silence();
            self.end("Interrupted");
            self.rt.cancel();
            gtk_main_quit();
            return;
        }
        if self.locked {
            return;
        }
        if a != self.panel.confirm && a != DIRTY {
            self.panel.confirm = 0;
        }
        if a == CLOSE {
            if self.manual && matches!(self.mode, 1 | 2) {
                self.panel.message("Finish recording before closing.");
                return;
            }
            gtk_widget_hide(self.panel.win);
            self.silence();
            return;
        }
        if a == UPDATES {
            let _ = Command::new("xdg-open")
                .arg("https://github.com/sudipbhatta12/Boli/releases/latest")
                .spawn()
                .map(reap);
            return;
        }
        if a == WARM && self.mode == 0 {
            self.panel.warm = !self.panel.warm;
            if self.panel.warm {
                let _ = atomic(&self.root.join("keep-ready"), "on");
                self.rt.prewarm();
            } else {
                let _ = fs::remove_file(self.root.join("keep-ready"));
                self.rt.cancel();
            }
            self.refresh();
            return;
        }
        if a == 0 {
            return;
        }
        if a >= POINT || a == BACK {
            if matches!(self.panel.page, OPEN | INSIGHTS) {
                self.panel.detail = a.checked_sub(POINT).map(|v| v as u64);
                self.refresh();
            }
            return;
        }
        if (FILTER..FILTER + 3).contains(&a) {
            let i = a - FILTER;
            self.panel.filter = (self.panel.filter != Some(i)).then_some(i);
            self.refresh();
            return;
        }
        if (METRIC..METRIC + 3).contains(&a) {
            self.panel.metric = a - METRIC;
            self.refresh();
            return;
        }
        if matches!(a, IMPORT | ATTACH) && self.mode == 0 {
            self.panel.attach = if a == ATTACH { self.panel.selected } else { 0 };
            file_import::choose(self.panel.win);
            return;
        }
        if a == FILE_READY {
            if let Some(path) = file_import::selected() {
                if self.mode != 0 {
                    self.panel.message("Finish the recording before importing.");
                } else if self.import_file(&path).is_err() {
                    let _ = fs::remove_file(self.root.join("import.pending"));
                    self.panel.message("Could not open this audio file.");
                }
            }
            return;
        }
        if (GENERAL..=RECOVERY).contains(&a) {
            self.panel.page = PANEL;
            self.panel.handle(a);
            self.refresh();
            return;
        }
        if a == NEXT_PAGE || a == PREV_PAGE {
            self.panel.offset = if a == PREV_PAGE {
                self.panel.offset.saturating_sub(PAGE_SIZE)
            } else {
                self.panel.offset + PAGE_SIZE
            };
            self.refresh();
            return;
        }
        if a == RESTORE_LIMIT {
            self.panel.pending_limit = None;
            self.refresh();
            return;
        }
        if (KEY..KEY + 64).contains(&a) {
            if self.mode != 0 {
                self.refresh();
                return;
            }
            if self
                .panel
                .bindings
                .set((a - KEY) / 16, (a - KEY) % 16, &self.root)
            {
                self.keys = Keys::new(self.panel.bindings.mask());
                self.panel.message("Shortcut saved.");
            } else {
                self.panel
                    .message("Choose a different key for the main shortcut first.")
            }
            self.refresh();
            return;
        }
        if a == CONFIRM_LIMIT || (LIMIT..LIMIT + LIMITS.len()).contains(&a) {
            if self.mode != 0 {
                self.refresh();
                return;
            }
            let value = if a == CONFIRM_LIMIT {
                let Some(n) = self.panel.pending_limit else {
                    return;
                };
                n
            } else {
                LIMITS[a - LIMIT]
            };
            if value > 0 && value < self.history.rows.len() && a != CONFIRM_LIMIT {
                self.panel.pending_limit = Some(value);
            } else {
                self.panel.pending_limit = None;
                if atomic(&self.history.dir.join("limit"), &value.to_string())
                    .and_then(|_| self.history.trim())
                    .is_err()
                {
                    self.panel.message("Could not update history.")
                }
            }
            self.refresh();
            return;
        }
        if (CHOOSE..CHOOSE + LANGUAGES.len()).contains(&a) || a == CLIP {
            if a == CLIP {
                self.panel.clip = !self.panel.clip;
                self.paste &= self.panel.clip;
                let flag = self.root.join("no-copy");
                if self.panel.clip {
                    let _ = fs::remove_file(flag);
                } else {
                    let _ = atomic(&flag, "off");
                }
            } else {
                self.lang = LANGUAGES[a - CHOOSE].1;
            }
            let _ = atomic(
                &self.root.join("preferences"),
                &format!("{} {}", self.lang as char, self.paste),
            );
            self.refresh();
            return;
        }
        if a >= REC_ACTION {
            let idx = (a - REC_ACTION) / 4;
            if self.mode != 0 || idx >= self.history.rows.len() {
                return;
            }
            match (a - REC_ACTION) % 4 {
                0 => self.play_row(idx),
                1 => self.retry_as(idx, b'I'),
                3 => self.retry_as(idx, b'E'),
                _ => self.retry(idx),
            }
            self.refresh();
            return;
        }
        if a == SOUND {
            let _ = Command::new("gnome-control-center")
                .arg("sound")
                .spawn()
                .map(reap);
            return;
        }
        if a == NOTE_FOLDER {
            let dir = self.root.join("notes");
            let _ = fs::create_dir_all(&dir);
            let _ = Command::new("xdg-open").arg(dir).spawn().map(reap);
            return;
        }
        if matches!(
            a,
            OPEN | PANEL
                | NOTES
                | MEETINGS
                | INSIGHTS
                | FORMAT
                | THEME
                | NEW
                | NOTE_COPY
                | NOTE_DEL
                | DIRTY
        ) || a >= 1000
        {
            if a == NOTE_DEL {
                self.confirm_time = Instant::now();
            }
            if !self.panel.handle(a) {
                self.refresh();
            }
            if matches!(a, OPEN | PANEL | NOTES | INSIGHTS | MEETINGS) {
                gtk_window_present(self.panel.win);
            }
            if a == NEW && !self.panel.title.is_null() {
                gtk_widget_grab_focus(self.panel.title);
            }
            return;
        }
        if a == NOTE_RETRY && self.mode == 0 {
            if let Some(i) = self.history.rows.iter().position(|e| {
                e.note_id() == Some(self.panel.selected) && e.dir.join("pending-note").exists()
            }) {
                self.retry(i)
            }
            return;
        }
        if a == NOTE_REC && self.mode == 0 {
            self.start(2, true);
            self.panel.recording_note = self.mode == 2;
            return;
        }
        if a == CANCEL {
            self.paste_at = None;
            self.keys.reset();
            if self.mode != 0 {
                self.end("Cancelled");
                if self.manual
                    && gtk_widget_get_visible(self.panel.win) == 0
                    && self
                        .history
                        .rows
                        .first()
                        .is_some_and(|x| x.status == "Cancelled")
                {
                    notice("Audio saved")
                }
            } else {
                self.silence();
                self.refresh()
            }
            return;
        }
        if a == STOP || a == START {
            if self.mode == 1 || self.mode == 2 {
                self.keys.reset();
                self.end("")
            } else if self.mode == 0 && a == START {
                self.start(2, true)
            }
            return;
        }
        if self.mode != 0 {
            self.panel
                .message("Finish or cancel the current dictation first.");
            return;
        }
        let i = if let Some(id) = self
            .panel
            .detail
            .filter(|_| a >= 100 && matches!(self.panel.page, OPEN | INSIGHTS))
        {
            let Some(i) = self.history.rows.iter().position(|e| e.id == id) else {
                return;
            };
            i
        } else {
            a % 100
                + if self.panel.page == OPEN && a >= 100 {
                    self.panel.offset
                } else {
                    0
                }
        };
        if a >= 100 && i >= self.history.rows.len() {
            return;
        }
        if a / 100 == 9 {
            let _ = Command::new("xdg-open")
                .arg(self.history.rows[i].dir.join("transcript.txt"))
                .spawn()
                .map(reap);
            return;
        }
        if a / 100 == 8 {
            if let Ok(t) = fs::read_to_string(self.history.rows[i].dir.join("raw.txt")) {
                clipboard(&t);
                self.panel.message("Original copied.");
            }
            return;
        }
        if a / 100 == 5 {
            self.panel.new_note(&self.history.rows[i].text);
            self.refresh();
            return;
        }
        if a / 100 == 6 {
            self.retry_as(i, b'I');
            return;
        }
        if (UNDO..UNDO + PAGE_SIZE).contains(&a) {
            let e = &mut self.history.rows[i];
            if fs::read_to_string(e.dir.join("previous.txt"))
                .and_then(|t| e.save(&t, "Restored"))
                .is_ok()
            {
                self.panel
                    .message("Previous transcript restored. Audio unchanged.");
            } else {
                self.panel.message("Could not restore that transcript.")
            }
            self.refresh();
            return;
        }
        if a == CLEAR || (DELETE..DELETE + PAGE_SIZE).contains(&a) {
            if self.panel.confirm != a {
                self.panel.confirm = a;
                self.confirm_time = Instant::now();
                self.refresh();
                return;
            }
            self.panel.confirm = 0;
            self.silence();
            if a == CLEAR {
                while !self.history.rows.is_empty() {
                    if self.history.remove(0).is_err() {
                        break;
                    }
                }
            } else if self.history.remove(i).is_err() {
                self.panel.message("Could not remove recording.")
            }
            self.refresh();
            return;
        }
        match a {
            PASTE | LANG => {
                if a == PASTE {
                    self.paste = !self.paste;
                    if self.paste {
                        self.panel.clip = true;
                        let _ = fs::remove_file(self.root.join("no-copy"));
                    }
                } else {
                    self.lang = match self.lang {
                        b'A' => b'I',
                        b'I' => b'N',
                        b'N' => b'S',
                        b'S' => b'E',
                        _ => b'A',
                    }
                }
                let _ = atomic(
                    &self.root.join("preferences"),
                    &format!("{} {}", self.lang as char, self.paste),
                );
            }
            LOGIN => {
                let enable = !logged_in();
                let ok = Command::new("systemctl")
                    .args(["--user", if enable { "enable" } else { "disable" }, UNIT])
                    .output()
                    .map(|r| r.status.success())
                    .unwrap_or(false);
                if !ok {
                    self.panel.message("Could not change the login setting.")
                }
            }
            FOLDER => {
                let _ = Command::new("xdg-open")
                    .arg(&self.history.dir)
                    .spawn()
                    .map(reap);
            }
            _ => match a / 100 {
                1 => {
                    let text = &self.history.rows[i].text;
                    if !text.is_empty() {
                        clipboard(text);
                        self.panel.message("Copied to clipboard.")
                    } else {
                        self.panel.message("Retry this recording to generate text.")
                    }
                    return;
                }
                2 => self.play_row(i),
                3 => {
                    self.retry(i);
                    return;
                }
                _ => return,
            },
        }
        self.refresh()
    }
    fn play_row(&mut self, i: usize) {
        let same = self
            .play
            .as_ref()
            .is_some_and(|v| v.0 == self.history.rows[i].id);
        self.silence();
        if !same {
            let row = &self.history.rows[i];
            if let Ok(p) = Command::new("pw-play")
                .arg(row.audio())
                .stderr(Stdio::null())
                .spawn()
            {
                self.play = Some((row.id, p));
            }
        }
    }
    unsafe fn control(&mut self) {
        while let Ok((mut cli, _)) = self.server.accept() {
            let _ = cli.set_read_timeout(Some(Duration::from_millis(100)));
            let mut buf = [0; 32];
            let n = cli.read(&mut buf).unwrap_or(0);
            let cmd = std::str::from_utf8(&buf[..n]).unwrap_or("");
            match cmd {
                "--status" => {
                    let _ = writeln!(
                        cli,
                        "{} keys={} locked={} language={} worker={} history={} login={}",
                        ["idle", "hold", "locked", "busy", "importing"][self.mode as usize],
                        self.keys.ready(),
                        self.locked,
                        self.lang as char,
                        self.rt.pid.load(Ordering::SeqCst),
                        self.history.rows.len(),
                        logged_in()
                    );
                }
                "--quit" => push(QUIT),
                "--background" => (),
                "" | "--show" => push(OPEN),
                _ => (),
            }
        }
    }
    unsafe fn tick(&mut self) {
        self.control();
        self.panel.autosave();
        if self.panel.check_clock()
            && matches!(self.panel.page, OPEN | INSIGHTS | PANEL)
            && gtk_widget_get_visible(self.panel.win) != 0
        {
            self.refresh();
        }
        if self
            .panel
            .escape
            .is_some_and(|t| t.elapsed() >= Duration::from_secs(2))
        {
            self.panel.escape = None;
            self.panel.message(if matches!(self.mode, 1 | 2) {
                "Listening"
            } else {
                "Processing…"
            });
            if !self.manual {
                overlay::show(self.bubble, self.mode);
            }
        }
        let queue = ACTIONS.with(|q| std::mem::take(&mut *q.borrow_mut()));
        for a in queue {
            self.action(a);
            if a == QUIT {
                return;
            }
        }
        if self.locked && self.last_lock.elapsed().as_secs() >= 5 {
            self.last_lock = Instant::now();
            self.locked = locked();
            if !self.locked && self.panel.warm {
                self.rt.prewarm();
            }
        }
        match self.keys.poll(self.mode, self.locked) {
            event @ (Action::Hold(k) | Action::Lock(k)) => {
                let old = self.lang;
                self.lang = self.panel.bindings.route(k, old);
                self.start(
                    if matches!(event, Action::Hold(_)) {
                        1
                    } else {
                        2
                    },
                    false,
                );
                self.lang = old;
            }
            Action::Finish => self.end(""),
            Action::Escape => self.escape(),
            Action::Cancel => self.action(CANCEL),
            _ => (),
        }
        if self.mode == 1 || self.mode == 2 {
            let sec = self.started.elapsed().as_secs();
            if !self.panel.timer.is_null() && self.panel.last_sec != sec {
                gtk_label_set_text(
                    self.panel.timer,
                    c(&format!("●   {:02}:{:02}", sec / 60, sec % 60)).as_ptr(),
                );
                self.panel.last_sec = sec;
            }
            if self.capture().is_err()
                || self.file.is_none() && self.started.elapsed().as_secs() > 5
            {
                self.end("Interrupted")
            } else if self.file.is_some()
                && self.history.rows[0].bytes >= u32::MAX as u64 - 2_000_000
            {
                self.end("")
            }
        }
        if self.mode == 4 {
            self.poll_import()
        }
        if self.mode == 3 && self.ended.elapsed().as_secs() > 180 {
            self.end("Timed out")
        }
        while let Ok(a) = self.rt.rx.try_recv() {
            self.answer(a)
        }
        if self.mode != 0
            && !self.manual
            && !self.panel.recording_note
            && self.last_tick.elapsed().as_millis() >= 45
        {
            overlay::pulse(self.bubble, self.level);
            self.last_tick = Instant::now();
        }
        if self.paste_at.is_some_and(|t| Instant::now() >= t) {
            let waited = self.paste_at.unwrap().elapsed();
            if !self.locked
                && self.mode == 0
                && !self.keys.clear()
                && waited < Duration::from_millis(800)
            {
                return;
            }
            self.paste_at = None;
            if !self.locked
                && self.mode == 0
                && self.keys.clear()
                && gtk_window_is_active(self.panel.win) == 0
            {
                let socket = env::var("XDG_RUNTIME_DIR").unwrap() + "/.ydotool_socket";
                if Path::new(&socket).exists() {
                    let pasted = Command::new("ydotool")
                        .env("YDOTOOL_SOCKET", socket)
                        .args(["key", "29:1", "47:1", "47:0", "29:0"])
                        .stdout(Stdio::null())
                        .stderr(Stdio::null())
                        .spawn()
                        .map(|mut p| {
                            std::thread::spawn(move || {
                                if !p.wait().is_ok_and(|s| s.success()) {
                                    notice("Copied · Ctrl+V to paste")
                                }
                            });
                        });
                    if pasted.is_err() {
                        notice("Copied · Ctrl+V to paste")
                    }
                } else {
                    notice("Copied · Ctrl+V to paste");
                }
            } else if !self.locked {
                notice("Copied · Ctrl+V to paste");
            }
        }
        if let Some((_, proc)) = &mut self.play {
            if let Ok(Some(_)) = proc.try_wait() {
                self.play = None;
                self.refresh()
            }
        }
        if self.panel.confirm != 0 && self.confirm_time.elapsed().as_secs() > 5 {
            self.panel.confirm = 0;
            self.refresh()
        }
    }
}
fn reap(mut c: Child) {
    std::thread::spawn(move || {
        let _ = c.wait();
    });
}
fn notice(msg: &str) {
    let _ = Command::new("notify-send")
        .args([
            "-a",
            "बोली",
            "-u",
            "low",
            "-t",
            "2000",
            "-h",
            "boolean:transient:true",
            msg,
        ])
        .spawn()
        .map(reap);
}
// The GLib loop sleeps on the masked shortcut device and control socket.
unsafe fn schedule(p: W, ms: u32) {
    TIMER.with(|id| {
        let old = id.replace(0);
        if old != 0 {
            g_source_remove(old);
        }
        if ms > 0 {
            id.set(g_timeout_add(ms, tick, p));
        }
    })
}
unsafe extern "C" fn readable(_: i32, _: u32, p: W) -> i32 {
    dispatch(p);
    1
}
unsafe extern "C" fn tick(p: W) -> i32 {
    TIMER.with(|id| id.set(0));
    dispatch(p);
    0
}
unsafe fn dispatch(p: W) {
    let app = &mut *(p as *mut App);
    // A shortcut change can replace the fd, even with the same numeric value.
    KEY_WATCH.with(|id| {
        let old = id.replace(0);
        if old != 0 {
            g_source_remove(old);
        }
    });
    app.tick();
    if let Some(fd) = app.keys.fd() {
        KEY_WATCH.with(|id| id.set(g_unix_fd_add(fd, 1, readable, p)));
    }
    let ms = if ACTIONS.with(|q| !q.borrow().is_empty()) {
        1
    } else if app.mode != 0 || app.keys.down.is_some() || app.paste_at.is_some() {
        18
    } else if app.play.is_some() || app.panel.needs_save() || app.panel.confirm != 0 {
        180
    } else if !app.keys.ready() || app.locked {
        4000
    } else if gtk_widget_get_visible(app.panel.win) != 0 {
        60000 - (now() % 60000) as u32
    } else {
        0
    };
    schedule(p, ms);
}
unsafe extern "C" fn quit(_: W) -> i32 {
    push(QUIT);
    0
}
fn main() -> io::Result<()> {
    unsafe {
        umask(0o077);
    }
    let root = env::current_exe()?.parent().unwrap().to_owned();
    let cmd = env::args().nth(1).unwrap_or_else(|| "--show".to_string());
    let runtime = PathBuf::from(env::var_os("XDG_RUNTIME_DIR").unwrap());
    let sock = runtime.join("boli.sock");
    let guard = File::create(runtime.join("boli.lock"))?;
    if unsafe { flock(guard.as_raw_fd(), 6) } != 0 {
        for _ in 0..30 {
            if let Ok(mut cli) = UnixStream::connect(&sock) {
                cli.write_all(cmd.as_bytes())?;
                if cmd == "--status" {
                    io::copy(&mut cli, &mut io::stdout())?;
                }
                return Ok(());
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        return Err(io::Error::other("Already starting"));
    }
    if cmd == "--quit" || cmd == "--status" {
        println!("stopped");
        return Ok(());
    }
    let _ = fs::remove_file(&sock);
    let server = UnixListener::bind(&sock)?;
    server.set_nonblocking(true)?;
    let _ = fs::remove_file(root.join("import.pending"));
    let history = History::load(root.join("history"))?;
    let prefs = fs::read_to_string(root.join("preferences")).unwrap_or_default();
    let lang = match prefs.as_bytes().first() {
        Some(b'I') => b'I',
        Some(b'S') => b'S',
        Some(b'N') => b'N',
        Some(b'E') => b'E',
        _ => b'A',
    };
    let paste = !prefs.ends_with("false") && !root.join("no-copy").exists();
    env::set_var("GDK_BACKEND", "x11");
    unsafe {
        g_set_prgname(c"boli".as_ptr());
        g_set_application_name(c"बोली".as_ptr());
        gtk_init(NIL, NIL);
        listen();
        let panel = Panel::new(&root);
        let keys = Keys::new(panel.bindings.mask());
        let bubble = overlay::new();
        let rt = Runtime::new(root.clone());
        let mut app = Box::new(App {
            root,
            history,
            rt,
            panel,
            bubble,
            keys,
            server,
            mic: None,
            file: None,
            play: None,
            audio: Audio::new(false),
            mode: 0,
            lang,
            paste,
            manual: false,
            locked: locked(),
            job: 0,
            idx: 0,
            level: 0.,
            ended: Instant::now(),
            started: Instant::now(),
            paste_at: None,
            last_tick: Instant::now(),
            last_lock: Instant::now(),
            confirm_time: Instant::now(),
        });
        if !app.locked && app.panel.warm {
            app.rt.prewarm();
        }
        if cmd != "--background" {
            push(OPEN)
        }
        let ptr = (&mut *app as *mut App).cast();
        CLIENT.with(|c| c.set(ptr));
        g_unix_fd_add(app.server.as_raw_fd(), 1, readable, ptr);
        schedule(ptr, 1);
        g_unix_signal_add(15, quit, NIL);
        g_unix_signal_add(2, quit, NIL);
        gtk_main();
        let _ = fs::remove_file(sock);
    }
    Ok(())
}
#[cfg(test)]
mod tests;
