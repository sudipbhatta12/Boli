use crate::history::{atomic, now};
use std::{
    fs, io,
    path::{Path, PathBuf},
};
pub type Rules = Vec<(String, String)>;
pub fn rules(root: &Path) -> Rules {
    fs::read_to_string(root.join("dictionary.tsv"))
        .unwrap_or_default()
        .lines()
        .filter_map(|l| l.split_once('\t'))
        .filter(|(a, b)| !a.is_empty() && !b.is_empty())
        .map(|(a, b)| (a.to_owned(), b.to_owned()))
        .collect()
}
fn word(ch: char) -> bool {
    ch.is_alphanumeric() || matches!(ch, '_' | '\u{900}'..='\u{963}' | '\u{200c}' | '\u{200d}')
}
pub fn apply(text: &str, rules: &Rules) -> String {
    if rules.is_empty() {
        return text.into();
    }
    let mut out = String::new();
    let mut rest = text;
    while let Some(ch) = rest.chars().next() {
        let boundary = rest.len() == text.len()
            || !word(text[..text.len() - rest.len()].chars().next_back().unwrap());
        if let Some((a, b)) = rules
            .iter()
            .filter(|(a, _)| {
                boundary
                    && rest
                        .get(..a.len())
                        .is_some_and(|x| x.eq_ignore_ascii_case(a))
                    && !rest[a.len()..].starts_with(word)
            })
            .max_by_key(|(a, _)| a.len())
        {
            out.push_str(b);
            rest = &rest[a.len()..];
            if b.ends_with(['.', '!', '?', '।']) && rest.starts_with(['.', '!', '?', '।']) {
                rest = &rest[rest.chars().next().unwrap().len_utf8()..]
            }
        } else {
            out.push(ch);
            rest = &rest[ch.len_utf8()..]
        }
    }
    out
}
pub fn notes(root: &Path) -> Vec<u64> {
    let mut ids: Vec<u64> = fs::read_dir(root.join("notes"))
        .into_iter()
        .flatten()
        .flatten()
        .filter(|x| x.file_type().is_ok_and(|f| f.is_file()))
        .filter_map(|x| x.file_name().to_str()?.strip_suffix(".txt")?.parse().ok())
        .collect();
    ids.sort_unstable_by(|a, b| b.cmp(a));
    ids
}
pub fn note(root: &Path, id: u64) -> PathBuf {
    root.join("notes").join(format!("{id}.txt"))
}
pub fn create(root: &Path, s: &str) -> io::Result<u64> {
    fs::create_dir_all(root.join("notes"))?;
    let id = now().max(notes(root).first().copied().unwrap_or_default() + 1);
    atomic(&note(root, id), s)?;
    Ok(id)
}
#[test]
fn words() {
    let r = vec![
        ("ए आई".into(), "AI".into()),
        ("ए".into(), "A".into()),
        ("nepal".into(), "नेपाल".into()),
        ("sign off".into(), "Best wishes.".into()),
    ];
    assert_eq!(
        apply("ए आई NEPAL Nepali. Sign off!", &r),
        "AI नेपाल Nepali. Best wishes."
    );
    assert_eq!(apply("एउटा एआई", &r), "एउटा एआई");
}
