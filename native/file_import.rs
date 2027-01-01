//! Decode a local file to a private staging file. Commit only after successful decoding.
use crate::{gtk::*, panel::*, push, App};
use std::{
    cell::RefCell,
    ffi::CStr,
    fs::{self, File},
    io::{self, Write},
    os::unix::ffi::OsStrExt,
    path::{Path, PathBuf},
    process::{Command, Stdio},
};
thread_local! {static FILE:RefCell<Option<PathBuf>>=const{RefCell::new(None)};}
unsafe extern "C" fn response(dialog: W, code: i32, _: W) {
    if code == -3 {
        let p = gtk_file_chooser_get_filename(dialog);
        if !p.is_null() {
            let path = PathBuf::from(std::ffi::OsStr::from_bytes(CStr::from_ptr(p).to_bytes()));
            g_free(p as W);
            FILE.with(|f| *f.borrow_mut() = Some(path));
            push(FILE_READY);
        }
    }
    gtk_native_dialog_destroy(dialog);
    g_object_unref(dialog);
}
pub unsafe fn choose(parent: W) {
    let d = gtk_file_chooser_native_new(
        c"Import audio, video or a calendar (.ics)".as_ptr(),
        parent,
        0,
        c"Import".as_ptr(),
        c"Cancel".as_ptr(),
    );
    gtk_native_dialog_set_modal(d, 1);
    connect(d, "response", response as W, 0);
    gtk_native_dialog_show(d);
}
pub fn selected() -> Option<PathBuf> {
    FILE.with(|x| x.borrow_mut().take())
}
impl App {
    pub unsafe fn import_file(&mut self, src: &Path) -> io::Result<()> {
        if !src.is_file() || self.mode != 0 {
            return Err(io::Error::other("not a local file"));
        }
        self.silence();
        self.paste_at = None;
        if !self.panel.save() {
            return Err(io::Error::other("note not saved"));
        }
        self.panel.import_title = None;
        if src
            .extension()
            .is_some_and(|s| s.eq_ignore_ascii_case("ics"))
        {
            if src.metadata()?.len() > 4_000_000 {
                self.panel.message("Choose a calendar file under 4 MB.");
                return Ok(());
            }
            let events = crate::meetings::events(&fs::read_to_string(src)?);
            if events.is_empty() {
                self.panel
                    .message("No named meetings found in this calendar.");
                return Ok(());
            }
            let n = events.len();
            for event in events.into_iter().rev() {
                let id = crate::library::create(&self.root, &event)?;
                crate::history::atomic(
                    &crate::library::note(&self.root, id).with_extension("meeting"),
                    "calendar",
                )?;
                self.panel.selected = id;
            }
            self.panel.page = MEETINGS;
            self.refresh();
            self.panel.message(&format!(
                "Imported {n} meeting notes. Attach a recording to transcribe."
            ));
            return Ok(());
        }
        if self.panel.page == MEETINGS
            || src.extension().is_some_and(|s| {
                ["mp4", "mov", "mkv", "avi", "webm"]
                    .iter()
                    .any(|v| s.eq_ignore_ascii_case(v))
            })
        {
            self.panel.import_title = Some(
                src.file_stem()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .replace(['\n', '\r'], " "),
            );
        }
        let file = self.root.join("import.pending");
        let mut out = File::create_new(file)?;
        out.write_all(&[0; 44])?;
        self.mic = Some(
            Command::new("ffmpeg")
                .args([
                    "-nostdin",
                    "-loglevel",
                    "error",
                    "-protocol_whitelist",
                    "file,pipe",
                    "-threads",
                    "2",
                    "-i",
                ])
                .arg(src)
                .args([
                    "-map", "0:a:0", "-vn", "-sn", "-dn", "-ac", "1", "-ar", "16000", "-f",
                    "s16le", "pipe:1",
                ])
                .stdin(Stdio::null())
                .stdout(Stdio::from(out))
                .stderr(Stdio::null())
                .spawn()?,
        );
        self.manual = true;
        self.mode(4);
        self.panel.message("Preparing audio…");
        Ok(())
    }
    pub unsafe fn poll_import(&mut self) {
        let done = match self.mic.as_mut().unwrap().try_wait() {
            Ok(Some(status)) => status.success(),
            Ok(None) => return,
            Err(_) => false,
        };
        self.stop_mic();
        let file = self.root.join("import.pending");
        let valid = done
            && file
                .metadata()
                .is_ok_and(|m| m.len() > 44 && m.len() < u32::MAX as u64);
        self.mode(0);
        if valid && self.history.import(&file).is_ok() {
            if let Some(title) = self.panel.import_title.take() {
                let link = || -> io::Result<u64> {
                    let id = if self.panel.attach != 0
                        && crate::library::note(&self.root, self.panel.attach).exists()
                    {
                        self.panel.attach
                    } else {
                        crate::library::create(&self.root, &format!("{title}\n"))?
                    };
                    crate::history::atomic(
                        &crate::library::note(&self.root, id).with_extension("meeting"),
                        "recording",
                    )?;
                    let d = &self.history.rows[0].dir;
                    crate::history::atomic(&d.join("note-id"), &id.to_string())?;
                    crate::history::atomic(&d.join("pending-note"), "1")?;
                    Ok(id)
                };
                if let Ok(id) = link() {
                    self.panel.page = MEETINGS;
                    self.panel.selected = id;
                } else {
                    self.panel
                        .message("Could not create meeting. Audio kept in Home.");
                    self.refresh();
                    return;
                }
            }
            self.retry(0);
            self.panel.message("Transcribing imported audio locally…");
        } else {
            let _ = fs::remove_file(file);
            self.panel
                .message("Could not import audio. Check the file format and free disk space.");
        }
    }
}
