#[path = "py.rs"]
mod py;
use py::*;
use std::{
    env,
    io::{self, Read, Write},
    path::PathBuf,
    process::{Command, Stdio},
};
pub struct Models {
    root: PathBuf,
    home: PathBuf,
    np: Py,
    ctor: Py,
    det: Option<Py>,
    en: Option<Py>,
    cpu_english: Option<Py>,
    ne: Option<Py>,
    indic: Option<Py>,
    shruti: Option<Py>,
    gpu: bool,
}
fn load(ctor: &Py, path: PathBuf, gpu: bool) -> Res<Py> {
    if !path.join("model.bin").is_file() {
        return Err(());
    }
    ctor.call(
        &[st(path.to_str().ok_or(())?)],
        &[
            ("device", st(if gpu { "cuda" } else { "cpu" })),
            (
                "compute_type",
                st(if gpu { "int8_float16" } else { "int8" }),
            ),
            ("cpu_threads", int(2)),
            ("num_workers", int(1)),
            ("local_files_only", flag(true)),
        ],
    )
}
fn energy(a: &[u8]) -> f64 {
    let s = a
        .chunks_exact(4)
        .map(|v| f32::from_le_bytes(v.try_into().unwrap()) as f64)
        .map(|v| v * v)
        .sum::<f64>();
    (s * 4. / a.len().max(1) as f64).sqrt()
}
fn voice(a: &[u8]) -> &[u8] {
    let peak = a
        .chunks_exact(4)
        .map(|v| f32::from_le_bytes(v.try_into().unwrap()).abs())
        .fold(0f32, f32::max);
    let audible = |v: &[u8]| {
        f32::from_le_bytes(v.try_into().unwrap()).abs() > (peak * 0.28).clamp(0.002, 0.012)
    };
    if let (Some(i), Some(j)) = (
        a.chunks_exact(4).position(audible),
        a.chunks_exact(4).rposition(audible),
    ) {
        if j > i + 4000 {
            return &a[(i.saturating_sub(640)) * 4..((j + 640) * 4).min(a.len())];
        }
    }
    a
}
impl Models {
    pub fn new() -> Res<Self> {
        Ok(Self {
            root: env::var_os("BOLI_MODELS")
                .map(PathBuf::from)
                .unwrap_or_else(|| env::current_exe().unwrap().parent().unwrap().into()),
            home: PathBuf::from(env::var_os("HOME").unwrap_or_default()),
            np: Py::module("numpy")?,
            ctor: Py::module("faster_whisper")?.attr("WhisperModel")?,
            det: None,
            en: None,
            cpu_english: None,
            ne: None,
            indic: None,
            shruti: None,
            gpu: true,
        })
    }
    // The compact recognizer can preserve English words within Nepali speech.
    fn load_compact(&mut self) -> Res<()> {
        if self.shruti.is_none() {
            let dir = self.root.join("shruti");
            self.shruti = Some(
                Py::module("shruti_onnx")?
                    .attr("Shruti")?
                    .call(&[st(dir.to_str().ok_or(())?)], &[("threads", int(2))])?,
            );
        }
        Ok(())
    }
    fn compact(&mut self, a: &[u8]) -> Res<String> {
        self.load_compact()?;
        self.shruti
            .as_ref()
            .ok_or(())?
            .attr("transcribe")?
            .call(
                &[self.array(a)?],
                &[("language", st("ne")), ("loops", st("cut"))],
            )?
            .get("text")?
            .text()
    }
    fn cuda_indic(&self) -> bool {
        self.gpu
            && env::var("CUDA_VISIBLE_DEVICES").unwrap_or_default() != "-1"
            && self.root.join("indic-gpu/model.onnx_data").is_file()
    }
    fn build_indic(&self, gpu: bool) -> Res<Py> {
        let opt = Py::module("onnxruntime")?
            .attr("SessionOptions")?
            .call(&[], &[])?;
        opt.set("intra_op_num_threads", int(2))?;
        opt.set("inter_op_num_threads", int(1))?;
        opt.set("enable_cpu_mem_arena", flag(false))?;
        opt.attr("add_session_config_entry")?
            .call(&[st("session.intra_op.allow_spinning"), st("0")], &[])?;
        let dir = self.root.join(if gpu { "indic-gpu" } else { "indic" });
        let mut kwargs = vec![("path", st(dir.to_str().ok_or(())?)), ("sess_options", opt)];
        if gpu {
            let cuda = Py::tuple(&[
                st("CUDAExecutionProvider"),
                Py::dict(&[
                    ("arena_extend_strategy", st("kSameAsRequested")),
                    ("cudnn_conv_algo_search", st("HEURISTIC")),
                    ("cudnn_conv_use_max_workspace", st("0")),
                ])?,
            ])?;
            kwargs.push(("providers", Py::tuple(&[cuda, st("CPUExecutionProvider")])?));
        } else {
            kwargs.push(("quantization", st("int8")));
        }
        Py::module("onnx_asr")?
            .attr("load_model")?
            .call(&[st("nemo-conformer-ctc")], &kwargs)
    }
    fn indic(&mut self, a: &[u8]) -> Res<String> {
        if self.indic.is_none() {
            if self.cuda_indic() {
                self.ne = None;
                self.indic = self.build_indic(true).ok();
            }
            if self.indic.is_none() {
                self.indic = Some(self.build_indic(false)?);
            }
        }
        self.indic
            .as_ref()
            .ok_or(())?
            .attr("recognize")?
            .call(&[self.array(a)?], &[])?
            .text()
    }
    fn nepali(&mut self, a: &[u8], mode: u8) -> Res<(&'static str, String)> {
        let mut quick = None;
        let check_mixed = mode == b'A'
            && a.len() > 3 * 64000
            && (!self.cuda_indic()
                || self
                    .scores(a)
                    .is_ok_and(|(en, indic)| en > 0.06 || indic < 0.35));
        if check_mixed || mode == b'S' {
            quick = self.compact(a).ok().filter(|x| !x.trim().is_empty());
            if mode == b'S' {
                if let Some(s) = quick.take() {
                    return Ok(("Shruti", s));
                }
            }
        }
        let mixed = quick.as_ref().is_some_and(|x| {
            x.split_whitespace()
                .filter(|s| s.chars().any(|c| c.is_ascii_alphabetic()))
                .count()
                >= 3
        });
        if mode == b'I' || (mode == b'A' && !mixed) {
            if let Ok(t) = self.indic(a) {
                if !t.trim().is_empty() {
                    return Ok(("नेपाली · Indic", t));
                }
            }
        }
        if mode != b'S' && mode != b'I' {
            self.warm(b'N')?;
            if let Some(m) = self.ne.as_ref() {
                if let Ok(t) = self.transcribe(m, a, b'N') {
                    if !t.trim().is_empty() {
                        return Ok(("NepTrans", t));
                    }
                }
            }
        }
        if let Some(t) = quick {
            return Ok(("Shruti", t));
        }
        if let Ok(t) = self.compact(a) {
            if !t.trim().is_empty() {
                return Ok(("Shruti", t));
            }
        }
        if let Ok(t) = self.indic(a) {
            if !t.trim().is_empty() {
                return Ok(("नेपाली · Indic", t));
            }
        }
        Ok(("Ratna", self.ratna(a)?))
    }
    fn warm(&mut self, k: u8) -> Res<()> {
        match k {
            b'A' if self.det.is_none() => {
                let p = self.root.join("detector");
                self.det = Some(load(&self.ctor, p.clone(), true).or_else(|_| {
                    self.gpu = false;
                    load(&self.ctor, p, false)
                })?);
            }
            b'E' if self.gpu && self.en.is_none() => {
                self.en = load(&self.ctor, self.root.join("english-gpu"), true).ok()
            }
            b'N' if (self.gpu || self.root.join("neptrans").is_dir()) && self.ne.is_none() => {
                if self.cuda_indic() {
                    self.indic = None;
                }
                self.ne = load(
                    &self.ctor,
                    if self.root.join("neptrans").is_dir() {
                        self.root.join("neptrans")
                    } else {
                        self.home.join("nepali-field-transcriber/models/neptrans")
                    },
                    self.gpu,
                )
                .ok()
            }
            _ => (),
        }
        Ok(())
    }
    fn array(&self, a: &[u8]) -> Res<Py> {
        self.np
            .attr("frombuffer")?
            .call(&[bytes(a), st("<f4")], &[])
    }
    fn detect(&self, a: &[u8]) -> Res<u8> {
        // Ignore room tone at the edges for classification only. Decode the original PCM.
        let trimmed = voice(a);
        let (mut en, mut indic) = self.scores(trimmed)?;
        if trimmed.len() != a.len() && en < 0.72 && indic < 0.5 {
            let (long_en, long_indic) = self.scores(a)?;
            if long_en > en || (long_indic > indic && en < 0.20) {
                en = long_en;
                indic = long_indic;
            }
        }
        Ok(if en >= 0.70 || (en > 0.30 && en > indic * 1.6) {
            b'E'
        } else {
            b'N'
        })
    }
    fn scores(&self, a: &[u8]) -> Res<(f64, f64)> {
        let d = self.det.as_ref().ok_or(())?;
        let scores = d
            .attr("detect_language")?
            .call(&[self.array(a)?], &[])?
            .at(2)?;
        let (mut en, mut indic) = (0., 0.);
        for pair in scores.items()? {
            let v = pair.at(1)?.number();
            match pair.at(0)?.text()?.as_str() {
                "en" => en = v,
                "ne" | "mr" | "hi" | "ur" | "bn" => indic += v,
                _ => (),
            }
        }
        Ok((en, indic))
    }
    // Split only on real pauses. Keep adjacent speech of the same language together.
    fn ranges(&self, a: &[u8]) -> Res<Vec<(u8, usize, usize)>> {
        if a.len() <= 4 * 64000 {
            return Ok(vec![(self.detect(a)?, 0, a.len())]);
        }
        let mut cuts = vec![0];
        let mut last = 0;
        let vad = Py::module("faster_whisper.vad")?;
        let opts = vad.attr("VadOptions")?.call(
            &[],
            &[
                ("min_silence_duration_ms", int(450)),
                ("speech_pad_ms", int(80)),
            ],
        )?;
        let spans = vad
            .attr("get_speech_timestamps")?
            .call(&[self.array(a)?, opts], &[])?
            .items()?;
        if spans.is_empty() {
            return Ok(vec![]);
        }
        for span in spans {
            let first = span.field("start")?;
            let split = ((first + last) / 2) * 4;
            if last > 0
                && first > last + 4800
                && split >= cuts.last().unwrap() + 115200
                && a.len() > split + 115200
            {
                cuts.push(split)
            }
            last = span.field("end")?;
        }
        // Silence at an edit or between speakers may be inside one VAD span.
        let mut quiet = 0;
        for (i, frame) in a.chunks_exact(1280).enumerate() {
            if energy(frame) < 0.00004 {
                quiet += 1;
                continue;
            }
            if quiet >= 32 {
                cuts.push((i - quiet / 2) * 1280);
            }
            quiet = 0;
        }
        cuts.sort_unstable();
        let mut prev = 0;
        cuts.retain(|&i| {
            if i == 0 {
                true
            } else if i >= prev + 115200 && a.len() > i + 115200 {
                prev = i;
                true
            } else {
                false
            }
        });
        cuts.push(a.len());
        let mut parts: Vec<(u8, usize, usize)> = vec![];
        for r in cuts.windows(2) {
            let s = &a[r[0]..r[1]];
            let mut k = self.detect(s)?;
            if k == b'N' && s.len() < 7 * 64000 {
                let (en, indic) = self.scores(s)?;
                if indic < 0.20 && en < 0.45 {
                    let start = r[0].saturating_sub(3 * 64000);
                    let end = (r[1] + 3 * 64000).min(a.len());
                    let (near, other) = self.scores(&a[start..end])?;
                    if near > 0.56 && near > other * 2.5 {
                        k = b'E';
                    }
                }
            }
            if let Some(t) = parts.last_mut() {
                if t.0 == k {
                    t.2 = r[1];
                    continue;
                }
            }
            parts.push((k, r[0], r[1]))
        }
        Ok(parts)
    }
    fn transcribe(&self, m: &Py, a: &[u8], k: u8) -> Res<String> {
        let v = Py::dict(&[
            ("min_silence_duration_ms", int(650)),
            ("speech_pad_ms", int(300)),
        ])?;
        let args = [
            ("language", st(if k == b'E' { "en" } else { "ne" })),
            ("task", st("transcribe")),
            (
                "beam_size",
                int(if k == b'E' && a.len() <= 4 * 64000 {
                    2
                } else {
                    3
                }),
            ),
            ("temperature", float(0.)),
            ("condition_on_previous_text", flag(false)),
            ("vad_filter", flag(a.len() > 4 * 64000)),
            ("vad_parameters", v),
        ];
        let it = m
            .attr("transcribe")?
            .call(&[self.array(a)?], &args)?
            .at(0)?;
        let mut words = vec![];
        for seg in it.items()? {
            words.push(seg.attr("text")?.text()?.trim().to_string())
        }
        Ok(words.join(" "))
    }
    fn cpu_en(&mut self, a: &[u8]) -> Res<String> {
        if !self.root.join("recognize").is_file() {
            // Auto already loaded this exact CPU model for language detection.
            let model = if !self.gpu && self.det.is_some() {
                self.det.as_ref().ok_or(())?
            } else {
                if self.cpu_english.is_none() {
                    self.cpu_english = Some(load(&self.ctor, self.root.join("detector"), false)?);
                }
                self.cpu_english.as_ref().ok_or(())?
            };
            let segments = model
                .attr("transcribe")?
                .call(
                    &[self.array(a)?],
                    &[
                        ("language", st("en")),
                        ("temperature", float(0.)),
                        ("beam_size", int(3)),
                        ("condition_on_previous_text", flag(false)),
                    ],
                )?
                .at(0)?;
            let mut words = vec![];
            for seg in segments.items()? {
                words.push(seg.attr("text")?.text()?)
            }
            return Ok(words.join("").trim().to_string());
        }
        let mut p = Command::new(self.root.join("recognize"))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .map_err(|_| ())?;
        p.stdin.take().ok_or(())?.write_all(a).map_err(|_| ())?;
        let out = p.wait_with_output().map_err(|_| ())?;
        if !out.status.success() {
            return Err(());
        }
        Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
    }
    fn ratna(&self, a: &[u8]) -> Res<String> {
        let path = |file: &str| st(self.root.join("ratna").join(file).to_str().unwrap());
        let model = Py::module("sherpa_onnx")?
            .attr("OnlineRecognizer")?
            .attr("from_transducer")?
            .call(
                &[],
                &[
                    ("tokens", path("tokens.txt")),
                    ("encoder", path("encoder.int8.onnx")),
                    ("decoder", path("decoder.int8.onnx")),
                    ("joiner", path("joiner.int8.onnx")),
                    ("num_threads", int(1)),
                    ("model_type", st("zipformer2")),
                    ("sample_rate", int(16000)),
                    ("feature_dim", int(80)),
                    ("decoding_method", st("greedy_search")),
                ],
            )?;
        let stream = model.attr("create_stream")?.call(&[], &[])?;
        let mut padded = a.to_vec();
        padded.resize(a.len() + 38400, 0);
        stream
            .attr("accept_waveform")?
            .call(&[int(16000), self.array(&padded)?], &[])?;
        stream.attr("input_finished")?.call(&[], &[])?;
        let args = [stream];
        while model.attr("is_ready")?.call(&args, &[])?.number() > 0. {
            model.attr("decode_stream")?.call(&args, &[])?;
        }
        model.attr("get_result")?.call(&args, &[])?.text()
    }
    pub fn handle(&mut self, k: u8, a: &[u8]) -> Res<String> {
        if a.is_empty() {
            if k == b'Z' {
                self.ne = None;
                self.shruti = None;
                return Ok("OK".into());
            }
            if k == b'W' {
                self.warm(b'A')?;
                let silence = vec![0; 64000];
                let _ = self.scores(&silence);
                self.warm(b'E')?;
                if let Some(m) = self.en.as_ref() {
                    let _ = self.transcribe(m, &silence, b'E');
                }
                if self.cuda_indic() {
                    let _ = self.indic(&silence);
                }
                return Ok("OK".into());
            }
            self.warm(k)?;
            return Ok("OK".into());
        }
        if a.len() < 9600 || energy(a) < 0.00006 {
            return Ok("silent\t".into());
        }
        if k == b'A' && self.det.is_none() {
            self.warm(k)?;
        }
        if k == b'P' {
            let lang = self.detect(a)?;
            if lang == b'E' {
                self.warm(lang)?;
            } else if !self.cuda_indic() {
                let _ = self.load_compact();
            } else if self.indic.is_none() && self.ne.is_none() {
                // Prepare the Nepali model while the microphone is still open.
                self.indic = self.build_indic(true).ok();
            }
            return Ok("OK".into());
        }
        let ranges = if k == b'A' {
            self.warm(k)?;
            let r = self.ranges(a)?;
            // VAD can miss quiet or short speech. A real recording must still be recoverable.
            if r.is_empty() && energy(a) > 0.002 {
                vec![(self.detect(a)?, 0, a.len())]
            } else {
                r
            }
        } else {
            vec![(k, 0, a.len())]
        };
        let mut parts = vec![];
        let mut names = vec![];
        for (lang, i, j) in ranges {
            let mut boosted = Vec::new();
            let audio = &a[i..j];
            let rms = energy(audio);
            let audio = if (0.00006..0.003).contains(&rms) {
                let gain = (0.015 / rms).min(32.) as f32;
                for v in audio.chunks_exact(4) {
                    boosted.extend(
                        (f32::from_le_bytes(v.try_into().unwrap()) * gain)
                            .clamp(-1., 1.)
                            .to_le_bytes(),
                    );
                }
                &boosted[..]
            } else {
                audio
            };
            let (engine, t) = if lang == b'E' {
                self.warm(lang)?;
                match self
                    .en
                    .as_ref()
                    .and_then(|m| self.transcribe(m, audio, lang).ok())
                    .filter(|s| !s.trim().is_empty())
                {
                    Some(t) => ("English", t),
                    None => (
                        if self.root.join("recognize").is_file() {
                            "TinyASR"
                        } else {
                            "English"
                        },
                        self.cpu_en(audio)?,
                    ),
                }
            } else {
                self.nepali(audio, k)?
            };
            if !t.trim().is_empty() {
                if !names.contains(&engine) {
                    names.push(engine)
                }
                // A CTC decoder can emit the same combining vowel twice.
                let mut clean = String::with_capacity(t.len());
                for c in t.chars() {
                    if !matches!(c, '\u{093e}'..='\u{094c}') || !clean.ends_with(c) {
                        clean.push(c);
                    }
                }
                parts.push(clean)
            }
        }
        Ok(format!("{}\t{}", names.join(" + "), parts.join(" ")))
    }
}
fn main() {
    py::init();
    let Ok(mut model) = Models::new() else {
        std::process::exit(2)
    };
    let mut input = io::stdin().lock();
    let mut output = io::stdout().lock();
    let mut header = [0; 5];
    while input.read_exact(&mut header).is_ok() {
        let n = u32::from_le_bytes(header[1..].try_into().unwrap()) as usize;
        if n > 32 * 64000 {
            break;
        }
        let mut a = vec![0; n];
        if input.read_exact(&mut a).is_err() {
            break;
        }
        let out = model
            .handle(header[0], &a)
            .unwrap_or_else(|_| "ERROR".to_string());
        if output
            .write_all(&(out.len() as u32).to_le_bytes())
            .and_then(|_| output.write_all(out.as_bytes()))
            .and_then(|_| output.flush())
            .is_err()
        {
            break;
        }
    }
}
