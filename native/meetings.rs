//! Calendar files supply titles and times only. Never fetch URLs or run attachments.
pub fn events(raw: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut title = String::new();
    let mut start = String::new();
    let mut active = false;
    for line in raw
        .replace("\r\n", "\n")
        .replace("\n ", "")
        .replace("\n\t", "")
        .lines()
    {
        if line == "BEGIN:VEVENT" {
            title.clear();
            start.clear();
            active = true;
            continue;
        }
        if !active {
            continue;
        }
        if line == "END:VEVENT" {
            if !title.is_empty() {
                out.push(format!("{title}\n{start}"));
            }
            active = false;
            if out.len() >= 500 {
                break;
            }
            continue;
        }
        if let Some((key, s)) = line.split_once(':') {
            match key.split(';').next().unwrap_or("") {
                "SUMMARY" => {
                    title = s
                        .replace("\\,", ",")
                        .replace("\\n", " ")
                        .chars()
                        .take(220)
                        .collect()
                }
                "DTSTART" if s.is_ascii() && s.len() >= 8 => {
                    start = format!("{}-{}-{}", &s[..4], &s[4..6], &s[6..8]);
                    if s.len() >= 13 {
                        start.push_str(&format!(
                            "   {}:{}{}",
                            &s[9..11],
                            &s[11..13],
                            if s.ends_with("Z") { " UTC" } else { "" }
                        ));
                    }
                    if let Some((_, zone)) = key.split_once("TZID=") {
                        start.push_str(&format!("   {zone}"))
                    }
                }
                _ => (),
            }
        }
    }
    out
}
#[test]
fn calendar() {
    assert_eq!(
        events("BEGIN:VEVENT\r\nSUMMARY:Team sync\r\nDTSTART:20270101T103000Z\r\nEND:VEVENT"),
        vec!["Team sync\n2027-01-01   10:30 UTC"]
    );
}
