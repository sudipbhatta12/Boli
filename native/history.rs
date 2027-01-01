//! Each recording owns a private folder. WAV files are repairable after interrupted writes.
use std::{
    fs::{self, File},
    io::{self, Seek, SeekFrom, Write},
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};
pub fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_millis() as u64
}
pub fn atomic(file: &Path, data: &str) -> io::Result<()> {
    let tmp = file.with_extension("pending");
    fs::write(&tmp, data)?;
    fs::rename(tmp, file)
}
pub fn fmt_time(s: u64) -> String {
    format!("{}:{:02}", s / 60, s % 60)
}
fn wav(bytes: u32) -> [u8; 44] {
    let mut a=*b"RIFF\0\0\0\0WAVEfmt \x10\0\0\0\x01\0\x01\0\x80\x3e\0\0\x00\x7d\0\0\x02\0\x10\0data\0\0\0\0";
    a[4..8].copy_from_slice(&(36 + bytes).to_le_bytes());
    a[40..44].copy_from_slice(&bytes.to_le_bytes());
    a
}
#[derive(Clone)]
pub struct Entry {
    pub id: u64,
    pub dir: PathBuf,
    pub text: String,
    pub status: String,
    pub bytes: u64,
}
impl Entry {
    pub fn failed(&self) -> bool {
        matches!(
            self.status.as_str(),
            "Cancelled"
                | "Failed"
                | "No speech"
                | "Partial"
                | "Interrupted"
                | "Timed out"
                | "Storage error"
                | "Imported"
        )
    }
    pub fn note_id(&self) -> Option<u64> {
        fs::read_to_string(self.dir.join("note-id"))
            .ok()?
            .parse()
            .ok()
    }
    pub fn audio(&self) -> PathBuf {
        self.dir.join("audio.wav")
    }
    pub fn words(&self) -> usize {
        self.text
            .split_whitespace()
            .filter(|s| s.chars().any(char::is_alphanumeric))
            .count()
    }
    pub fn seconds(&self) -> u64 {
        ((self.bytes + 16000) / 32000).max(1)
    }
    pub fn status(&mut self, s: &str) {
        self.status = s.into();
        let _ = atomic(&self.dir.join("status"), s);
    }
    pub fn save(&mut self, s: &str, engine: &str) -> io::Result<()> {
        if !self.text.is_empty() && self.text != s {
            atomic(&self.dir.join("previous.txt"), &self.text)?;
        }
        atomic(&self.dir.join("transcript.txt"), s)?;
        self.text = s.into();
        self.status(engine);
        Ok(())
    }
    pub fn recover_partial(&mut self) {
        if self.text.is_empty() {
            if let Ok(t) = fs::read_to_string(self.dir.join("partial.txt")) {
                if !t.is_empty() {
                    let _ = self.save(&t, "Partial");
                }
            }
        }
    }
    pub fn repair(&mut self) -> io::Result<()> {
        let mut f = File::options().write(true).open(self.audio())?;
        self.bytes = f.metadata()?.len().saturating_sub(44);
        f.seek(SeekFrom::Start(0))?;
        f.write_all(&wav(self.bytes as u32))?;
        f.sync_data()
    }
}
pub struct History {
    pub dir: PathBuf,
    pub rows: Vec<Entry>,
}
impl History {
    pub fn load(dir: PathBuf) -> io::Result<Self> {
        fs::create_dir_all(&dir)?;
        let mut rows = vec![];
        for item in fs::read_dir(&dir)?.flatten() {
            let Ok(id) = item.file_name().to_string_lossy().parse::<u64>() else {
                continue;
            };
            if !item.file_type()?.is_dir() {
                continue;
            }
            let d = item.path();
            let bytes = fs::metadata(d.join("audio.wav"))
                .map(|x| x.len().saturating_sub(44))
                .unwrap_or(0);
            if bytes == 0 {
                fs::remove_dir_all(&d)?;
                continue;
            }
            let mut row = Entry {
                id,
                bytes,
                text: fs::read_to_string(d.join("transcript.txt")).unwrap_or_default(),
                status: fs::read_to_string(d.join("status")).unwrap_or_default(),
                dir: d,
            };
            if matches!(row.status.as_str(), "" | "Recording" | "Transcribing") {
                row.repair()?;
                row.recover_partial();
                row.status("Interrupted")
            }
            row.recover_partial();
            rows.push(row)
        }
        rows.sort_by_key(|x| std::cmp::Reverse(x.id));
        let mut h = Self { dir, rows };
        h.trim()?;
        Ok(h)
    }
    pub fn limit(&self) -> usize {
        fs::read_to_string(self.dir.join("limit"))
            .ok()
            .and_then(|x| x.trim().parse::<usize>().ok())
            .filter(|x| [0, 10, 25, 50, 100].contains(x))
            .unwrap_or(10)
    }
    pub fn trim(&mut self) -> io::Result<()> {
        let limit = self.limit();
        if limit == 0 {
            return Ok(());
        }
        while self.rows.len() > limit {
            self.remove(self.rows.len() - 1)?;
        }
        Ok(())
    }
    pub fn remove(&mut self, i: usize) -> io::Result<()> {
        fs::remove_dir_all(&self.rows[i].dir)?;
        self.rows.remove(i);
        Ok(())
    }
    pub fn import(&mut self, staged: &Path) -> io::Result<()> {
        let id = now().max(self.rows.first().map(|r| r.id + 1).unwrap_or_default());
        let dir = self.dir.join(id.to_string());
        fs::create_dir(&dir)?;
        let mut row = Entry {
            id,
            dir,
            bytes: 0,
            text: String::new(),
            status: String::new(),
        };
        fs::rename(staged, row.audio())?;
        row.repair()?;
        row.status("Imported");
        self.rows.insert(0, row);
        self.trim()
    }
    pub fn create(&mut self, first: &[u8]) -> io::Result<File> {
        let id = now().max(self.rows.first().map(|r| r.id + 1).unwrap_or_default());
        let dir = self.dir.join(id.to_string());
        fs::create_dir(&dir)?;
        let mut row = Entry {
            id,
            dir,
            bytes: first.len() as u64,
            text: String::new(),
            status: String::new(),
        };
        let mut f = File::create_new(row.audio())?;
        f.write_all(&wav(first.len() as u32))?;
        f.write_all(first)?;
        row.status("Recording");
        self.rows.insert(0, row);
        self.trim()?;
        Ok(f)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn unlimited() {
        let dir = std::env::temp_dir().join(format!("boli-keep-{}", now()));
        let mut h = History::load(dir.clone()).unwrap();
        atomic(&dir.join("limit"), "0").unwrap();
        for _ in 0..128 {
            h.create(&[0; 256]).unwrap();
            h.rows[0].status("Cancelled");
        }
        let mut x = History::load(dir.clone()).unwrap();
        assert_eq!(x.rows.len(), 128);
        assert!(x.rows[127].failed());
        atomic(&dir.join("limit"), "25").unwrap();
        x.trim().unwrap();
        assert_eq!(x.rows.len(), 25);
        fs::remove_dir_all(dir).unwrap();
    }
    #[test]
    fn rotation_and_repair() {
        let dir = std::env::temp_dir().join(format!("dictation-test-{}", now()));
        let mut h = History::load(dir.clone()).unwrap();
        for i in 0..12 {
            let mut f = h.create(&[0; 1600]).unwrap();
            f.write_all(&[0; 6400]).unwrap();
            if i < 11 {
                h.rows[0].repair().unwrap();
                h.rows[0]
                    .save(&format!("नमस्ते नेपाल {i}"), "NepTrans")
                    .unwrap()
            }
        }
        atomic(&h.rows[0].dir.join("partial.txt"), "आंशिक transcript").unwrap();
        let mut t = History::load(dir.clone()).unwrap();
        assert_eq!(t.rows[0].text, "आंशिक transcript");
        assert_eq!(t.rows.len(), 10);
        assert_eq!(t.rows[9].text, "नमस्ते नेपाल 2");
        assert_eq!(t.rows[9].words(), 3);
        assert_eq!(t.rows[0].status, "Interrupted");
        assert_eq!(
            &fs::read(t.rows[0].audio()).unwrap()[40..44],
            &8000u32.to_le_bytes()
        );
        for _ in 0..10 {
            t.remove(0).unwrap()
        }
        fs::remove_dir(dir).unwrap();
    }
}
