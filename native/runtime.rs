//! Isolated recognizer with an ordered queue, preloading and a low-memory option.
use std::{
    env,
    io::{self, Read, Write},
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    sync::{
        atomic::{AtomicU32, AtomicU64, Ordering::*},
        mpsc::*,
        Arc,
    },
    thread,
    time::Duration,
};
extern "C" {
    pub fn kill(pid: i32, sig: i32) -> i32;
}
pub enum Task {
    Begin(u64, u8),
    Preview(u64, Vec<u8>),
    Chunk(u64, Vec<u8>, bool),
    Forget,
    Drain(SyncSender<()>),
    ReadError(u64),
}
pub struct Answer {
    pub complete: bool,
    pub id: u64,
    pub text: String,
    pub engine: String,
    pub failed: bool,
}
pub struct Runtime {
    pub tx: Sender<Task>,
    pub rx: Receiver<Answer>,
    pub pid: Arc<AtomicU32>,
    pub active: Arc<AtomicU64>,
}
fn launch(root: &Path, cpu: bool) -> io::Result<Child> {
    let envdir = if root.join("standalone").is_file() {
        root.join(".venv")
    } else {
        PathBuf::from(env::var_os("HOME").unwrap()).join("nepali-field-transcriber/.venv")
    };
    let pyhome = envdir
        .join("bin/python")
        .canonicalize()?
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .to_owned();
    let base = envdir.join("lib/python3.12/site-packages");
    let lite = root.join(".venv/lib/python3.12/site-packages");
    let libs = ["cublas", "cuda_runtime", "cudnn"].map(|v| base.join("nvidia").join(v).join("lib"));
    let extra = root.join("cuda-runtime");
    let gpu_path = if cpu || env::var("CUDA_VISIBLE_DEVICES").as_deref() == Ok("-1") {
        root.join("vendor")
    } else {
        extra.clone()
    };
    let paths = env::join_paths(
        libs.into_iter()
            .chain([
                extra.join("nvidia/cufft/lib"),
                extra.join("nvidia/curand/lib"),
            ])
            .chain([lite.join("sherpa_onnx/lib"), pyhome.join("lib")]),
    )
    .unwrap();
    let mut cmd = Command::new(root.join("infer"));
    if cpu {
        cmd.env("CUDA_VISIBLE_DEVICES", "-1");
    }
    cmd.env("PYTHONHOME", pyhome)
        .env("PYTHONNOUSERSITE", "1")
        .env(
            "PYTHONPATH",
            env::join_paths([gpu_path, base, lite, root.join("vendor")]).unwrap(),
        )
        .env("LD_LIBRARY_PATH", paths)
        .env("HF_HUB_OFFLINE", "1")
        .env("HF_HUB_DISABLE_TELEMETRY", "1")
        .env("OMP_NUM_THREADS", "2")
        .env("OPENBLAS_NUM_THREADS", "1")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
}
fn request(p: &mut Child, k: u8, pcm: &[u8]) -> io::Result<String> {
    let mut buf = Vec::with_capacity(5 + pcm.len() * 2);
    buf.push(k);
    buf.extend(((pcm.len() * 2) as u32).to_le_bytes());
    for a in pcm.chunks_exact(2) {
        buf.extend((i16::from_le_bytes([a[0], a[1]]) as f32 / 32768.).to_le_bytes())
    }
    let w = p.stdin.as_mut().unwrap();
    w.write_all(&buf)?;
    w.flush()?;
    let r = p.stdout.as_mut().unwrap();
    let mut size = [0; 4];
    r.read_exact(&mut size)?;
    let len = u32::from_le_bytes(size) as usize;
    if len > 1000000 {
        return Err(io::Error::other("invalid output"));
    }
    buf.resize(len, 0);
    r.read_exact(&mut buf)?;
    let s = String::from_utf8_lossy(&buf).to_string();
    if s == "ERROR" {
        Err(io::Error::other("inference"))
    } else {
        Ok(s)
    }
}
fn end(proc: &mut Option<Child>, pid: &AtomicU32) {
    pid.store(0, SeqCst);
    if let Some(mut p) = proc.take() {
        let _ = p.kill();
        let _ = p.wait();
    }
}
impl Runtime {
    pub fn new(root: PathBuf) -> Self {
        let (tx, q) = channel();
        let (back, rx) = channel();
        let pid = Arc::new(AtomicU32::new(0));
        let active = Arc::new(AtomicU64::new(0));
        let (p, id) = (pid.clone(), active.clone());
        thread::spawn(move || {
            let mut child = None;
            let mut lang = b'A';
            let mut engines = Vec::<String>::new();
            let mut parts = Vec::new();
            let mut failed = false;
            loop {
                let next = if child.is_some() {
                    q.recv_timeout(Duration::from_secs(30))
                } else {
                    q.recv().map_err(|_| RecvTimeoutError::Disconnected)
                };
                let msg = match next {
                    Ok(m) => m,
                    Err(e) => {
                        if e == RecvTimeoutError::Timeout
                            && !cfg!(test)
                            && root.join("keep-ready").is_file()
                            && child.is_some()
                        {
                            if let Some(ch) = child.as_mut() {
                                if request(ch, b'Z', &[]).is_err() {
                                    end(&mut child, &p);
                                }
                            }
                            continue;
                        }
                        end(&mut child, &p);
                        if e == RecvTimeoutError::Disconnected {
                            break;
                        }
                        continue;
                    }
                };
                let (job, op, data, finalize) = match msg {
                    Task::Drain(done) => {
                        let _ = done.send(());
                        continue;
                    }
                    Task::ReadError(j) => {
                        if j == id.load(SeqCst) {
                            failed = true;
                        }
                        continue;
                    }
                    Task::Forget => {
                        end(&mut child, &p);
                        parts.clear();
                        engines.clear();
                        continue;
                    }
                    Task::Begin(i, k) => {
                        lang = k;
                        failed = false;
                        parts.clear();
                        engines.clear();
                        (i, k, vec![], false)
                    }
                    Task::Preview(i, data) => (i, b'P', data, false),
                    Task::Chunk(i, data, last) => (i, lang, data, last),
                };
                if job != id.load(SeqCst) {
                    continue;
                }
                // A warm-up failure is recoverable. Retry the affected audio on a
                // fresh CPU worker, and keep processing later chunks after errors.
                for attempt in 0..2 {
                    if job != id.load(SeqCst) {
                        break;
                    }
                    if child.is_none() {
                        child = launch(&root, attempt == 1).ok();
                        if let Some(ch) = &child {
                            p.store(ch.id(), SeqCst);
                        }
                    }
                    if job != id.load(SeqCst) {
                        end(&mut child, &p);
                        break;
                    }
                    let result = child.as_mut().and_then(|ch| request(ch, op, &data).ok());
                    if let Some(s) = result {
                        if let Some((name, t)) = s.split_once('\t') {
                            if !t.is_empty() {
                                parts.push(t.to_string());
                                for n in name.split(" + ") {
                                    if !engines.iter().any(|x| x == n) {
                                        engines.push(n.to_string())
                                    }
                                }
                            }
                        }
                        break;
                    }
                    end(&mut child, &p);
                    if data.is_empty() || op == b'P' {
                        break;
                    }
                    if attempt == 1 {
                        failed = true;
                    }
                }
                if finalize || (op != b'P' && !data.is_empty()) {
                    let _ = back.send(Answer {
                        complete: finalize,
                        id: job,
                        text: parts.join(" "),
                        engine: engines.join(" + "),
                        failed,
                    });
                }
                if finalize {
                    parts.clear();
                    engines.clear()
                }
            }
        });
        Self {
            tx,
            rx,
            pid,
            active,
        }
    }
    pub fn prewarm(&self) {
        self.begin(0, b'W');
    }
    pub fn begin(&self, i: u64, k: u8) {
        self.active.store(i, SeqCst);
        let _ = self.tx.send(Task::Begin(i, k));
    }
    pub fn cancel(&self) {
        self.active.store(0, SeqCst);
        let p = self.pid.swap(0, SeqCst);
        if p > 0 {
            unsafe {
                kill(p as i32, 9);
            }
        }
        let _ = self.tx.send(Task::Forget);
    }
}
pub struct Audio {
    pub data: Vec<u8>,
    quiet: usize,
    frame: Vec<u8>,
    preview: bool,
}
impl Audio {
    pub fn new(auto: bool) -> Self {
        Self {
            data: Vec::new(),
            quiet: 0,
            frame: Vec::with_capacity(1280),
            preview: auto,
        }
    }
    pub fn push(&mut self, id: u64, tx: &Sender<Task>, mut a: &[u8]) -> f64 {
        // Microphone reads can be any length. Keep pause detection identical on replay.
        let mut level = 0.0_f64;
        while !a.is_empty() {
            let len = (1280 - self.frame.len()).min(a.len());
            self.frame.extend_from_slice(&a[..len]);
            a = &a[len..];
            if self.frame.len() == 1280 {
                let mut frame = std::mem::take(&mut self.frame);
                level = level.max(self.push_frame(id, tx, &frame));
                frame.clear();
                self.frame = frame;
            }
        }
        level
    }
    fn push_frame(&mut self, id: u64, tx: &Sender<Task>, a: &[u8]) -> f64 {
        let rms = (a
            .chunks_exact(2)
            .map(|b| (i16::from_le_bytes([b[0], b[1]]) as f64 / 32768.).powi(2))
            .sum::<f64>()
            / (a.len() / 2).max(1) as f64)
            .sqrt();
        self.data.extend_from_slice(a);
        if self.preview && self.data.len() >= 80000 {
            self.preview = false;
            let _ = tx.send(Task::Preview(id, self.data.clone()));
        }
        self.quiet = if rms < 0.0025 {
            self.quiet + a.len()
        } else {
            0
        };
        if self.data.len() >= 7 * 32000 && self.quiet >= 11200 {
            self.flush(id, tx, false);
        } else if self.data.len() >= 15 * 32000 {
            // Select the quietest 60 ms in the final 3 seconds. Keep all samples in order.
            let start = self.data.len() - 3 * 32000;
            let split = self.data[start..]
                .chunks_exact(1920)
                .enumerate()
                .min_by_key(|(_, x)| {
                    x.chunks_exact(2)
                        .map(|v| (i16::from_le_bytes([v[0], v[1]]) as i64).pow(2))
                        .sum::<i64>()
                })
                .map(|(i, _)| start + i * 1920 + 960)
                .unwrap_or(self.data.len());
            let tail = self.data.split_off(split);
            self.flush(id, tx, false);
            self.data = tail;
        }
        (rms * 10.).min(1.)
    }
    pub fn flush(&mut self, id: u64, tx: &Sender<Task>, last: bool) {
        if last {
            self.data.append(&mut self.frame);
        }
        let _ = tx.send(Task::Chunk(id, std::mem::take(&mut self.data), last));
        self.quiet = 0;
    }
}
#[cfg(test)]
#[test]
fn idle_release() {
    let root = std::env::current_exe()
        .unwrap()
        .parent()
        .unwrap()
        .to_path_buf();
    let r = Runtime::new(root);
    r.begin(1, b'A');
    for _ in 0..40 {
        if r.pid.load(SeqCst) != 0 {
            break;
        }
        thread::sleep(Duration::from_millis(100));
    }
    let first = r.pid.load(SeqCst);
    assert!(first > 0);
    let pcm = std::fs::read("en.pcm").unwrap();
    r.tx.send(Task::Chunk(1, pcm.clone(), true)).unwrap();
    let a = r.rx.recv_timeout(Duration::from_secs(45)).unwrap();
    assert!(a.text.contains("Americans"));
    r.begin(2, b'A');
    r.tx.send(Task::Chunk(2, pcm, true)).unwrap();
    let b = r.rx.recv_timeout(Duration::from_secs(45)).unwrap();
    assert!(b.text.contains("Americans"));
    assert_eq!(first, r.pid.load(SeqCst));
    eprintln!("Reused worker {first}");
    thread::sleep(Duration::from_secs(28));
    assert_eq!(first, r.pid.load(SeqCst));
    thread::sleep(Duration::from_secs(4));
    assert_eq!(0, r.pid.load(SeqCst));
    assert!(!PathBuf::from(format!("/proc/{first}")).exists());
}

#[cfg(test)]
#[test]
fn continuous_capture() {
    let (tx, rx) = channel();
    let mut a = Audio::new(false);
    let block = [24; 1280];
    let mut n = 0;
    for _ in 0..120000 {
        a.push(1, &tx, &block);
        if let Ok(Task::Chunk(_, x, _)) = rx.try_recv() {
            assert!(x.len() <= 896000);
            n += x.len();
        }
    }
    a.flush(1, &tx, true);
    if let Ok(Task::Chunk(_, x, true)) = rx.try_recv() {
        n += x.len();
    }
    assert_eq!(n, 120000 * 1280);
}

#[test]
fn identical_chunks_on_replay() {
    let data = (0..835122usize)
        .map(|n| {
            if (220000..255000).contains(&n) {
                0
            } else {
                n as u8
            }
        })
        .collect::<Vec<_>>();
    let deliver = |block| {
        let mut a = Audio::new(false);
        let (tx, rx) = channel();
        for piece in data.chunks(block) {
            a.push(1, &tx, piece);
        }
        a.flush(1, &tx, true);
        rx.try_iter()
            .map(|t| match t {
                Task::Chunk(_, b, _) => b,
                _ => panic!(),
            })
            .collect::<Vec<_>>()
    };
    let chunks = deliver(4096);
    assert_eq!(chunks, deliver(1280));
    assert_eq!(chunks.concat(), data);
}
