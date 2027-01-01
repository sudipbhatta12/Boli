//! Conservative spoken-formatting rules. Never change file paths, numbers or names via a language model.
fn plain(s: &str) -> String {
    s.trim_matches(|c: char| ".,?!।:;".contains(c))
        .to_lowercase()
}
fn end(s: &str) -> bool {
    s.ends_with(['.', '!', '?', '।', '…'])
}
fn cap(s: &str) -> String {
    let mut chars = s.chars();
    match chars.next() {
        Some(c)
            if c.is_ascii_lowercase()
                && !s.contains(['@', '/', '.'])
                && !s.chars().any(|c| c.is_ascii_uppercase()) =>
        {
            format!("{}{}", c.to_ascii_uppercase(), chars.as_str())
        }
        _ => s.into(),
    }
}
fn flush(lines: &mut Vec<String>, line: &mut String) {
    let t = line.trim();
    if t.is_empty() {
        return;
    }
    let mut s = t.to_owned();
    if !end(&s)
        && !s.ends_with([',', ':', ';', '”', '"', '»', ')', '/'])
        && s.split_whitespace().count() >= 3
        && !matches!(
            plain(s.split_whitespace().last().unwrap_or("")).as_str(),
            "and" | "because" | "but" | "the" | "to" | "यदि" | "तर" | "र" | "अनि" | "किनभने"
        )
        && !s.starts_with("• ")
        && !s.starts_with(|x: char| x.is_ascii_digit())
    {
        s.push(
            if s.chars()
                .filter(|c| c.is_alphabetic())
                .next_back()
                .is_some_and(|c| ('\u{900}'..='\u{97f}').contains(&c))
            {
                '।'
            } else {
                '.'
            },
        );
    }
    lines.push(s);
    line.clear()
}
pub fn structure(raw: &str) -> String {
    let words = raw.split_whitespace().collect::<Vec<_>>();
    let keys: Vec<String> = words.iter().map(|w| plain(w)).collect();
    let numbers = [
        ["one", "एक", "1", "१"],
        ["two", "दुई", "2", "२"],
        ["three", "तीन", "3", "३"],
        ["four", "चार", "4", "४"],
        ["five", "पाँच", "5", "५"],
    ];
    if (3..=5).contains(&keys.len())
        && keys
            .iter()
            .zip(numbers)
            .all(|(k, row)| row.contains(&k.as_str()))
    {
        let mut s = cap(&keys[0]);
        for x in &keys[1..] {
            s.push_str(", ");
            s.push_str(x);
        }
        s.push(if keys[0].chars().next().unwrap().is_ascii() {
            '.'
        } else {
            '।'
        });
        return s;
    }
    let mut ordinals = [
        ["first", "firstly", "पहिलो", "पहिलोमा"],
        ["second", "secondly", "दोस्रो", "दोश्रो"],
        ["third", "thirdly", "तेस्रो", "तेश्रो"],
        ["fourth", "fourthly", "चौथो", "चौथोमा"],
        ["fifth", "fifthly", "पाँचौं", "पाँचौँ"],
    ];
    // Only treat cardinal numbers as list markers at the start of an
    // explicit three-item enumeration, never during an uninterrupted count.
    if keys
        .first()
        .is_some_and(|k| numbers[0].contains(&k.as_str()))
    {
        let mut at = 0;
        for row in &numbers {
            if let Some(i) = keys.iter().position(|k| row.contains(&k.as_str())) {
                if i < at || i + 1 >= keys.len() {
                    break;
                }
                at = i + 2;
                if row == &numbers[2] {
                    ordinals = numbers;
                    break;
                }
            } else {
                break;
            }
        }
    }
    let list = keys
        .iter()
        .position(|k| ordinals[0].contains(&k.as_str()))
        .is_some_and(|i| {
            keys[i + 1..]
                .iter()
                .any(|k| ordinals[1].contains(&k.as_str()))
        })
        && !keys.windows(2).any(|k| {
            matches!(
                k[1].as_str(),
                "time"
                    | "place"
                    | "floor"
                    | "half"
                    | "day"
                    | "year"
                    | "name"
                    | "class"
                    | "पटक"
                    | "दिन"
                    | "वर्ष"
                    | "तला"
            ) && ordinals.iter().any(|row| row.contains(&k[0].as_str()))
        });
    let (mut next, mut i, mut sentences) = (0usize, 0, 0);
    let mut line = String::new();
    let mut lines = Vec::new();
    while i < words.len() {
        let k = keys[i].as_str();
        let pair = format!(
            "{} {}",
            k,
            keys.get(i + 1).map(String::as_str).unwrap_or("")
        );
        let para = matches!(
            pair.as_str(),
            "new paragraph" | "next paragraph" | "नयाँ अनुच्छेद" | "नयाँ प्याराग्राफ" | "अर्को अनुच्छेद"
        );
        let bullet = matches!(
            pair.as_str(),
            "bullet point" | "next bullet" | "बुलेट पोइन्ट" | "अर्को बुँदा" | "नयाँ बुँदा"
        );
        let newline = matches!(
            pair.as_str(),
            "new line" | "नयाँ लाइन" | "अर्को लाइन" | "नयाँ हरफ"
        );
        if para || bullet || newline {
            flush(&mut lines, &mut line);
            sentences = 0;
            if para && !lines.is_empty() {
                lines.push(String::new())
            }
            if bullet {
                line.push_str("• ")
            }
            i += 2;
            continue;
        }
        if list && next < ordinals.len() && ordinals[next].contains(&k) && i + 1 < words.len() {
            if next == 0 && !line.is_empty() {
                let len = line.trim_end_matches([',', '.', '।']).len();
                line.truncate(len);
                line.push(':');
            }
            if next > 0 {
                let len = line.trim_end_matches([',', ';']).len();
                line.truncate(len);
            }
            flush(&mut lines, &mut line);
            next += 1;
            line = format!("{next}. ");
            i += 1;
            continue;
        }
        let (mark, n) = match pair.as_str() {
            "question mark" | "प्रश्न चिह्न" | "प्रश्न चिन्ह" => {
                ("?", 2)
            }
            "full stop" => (".", 2),
            "पूर्ण विराम" | "पूर्ण बिराम" => ("।", 2),
            "exclamation mark" => ("!", 2),
            _ => match k {
                "comma" | "अल्पविराम" => (",", 1),
                "पूर्णविराम" => ("।", 1),
                _ => ("", 0),
            },
        };
        if n > 0 && !line.is_empty() {
            let len = line.trim_end_matches([',', '.', '।', '!', '?']).len();
            line.truncate(len);
            line.push_str(mark);
            i += n;
            continue;
        }
        let w = words[i];
        if next == 0 && end(&line) {
            sentences += 1;
            if sentences >= 3 {
                flush(&mut lines, &mut line);
                lines.push(String::new());
                sentences = 0
            }
        }
        let start = line.is_empty() || end(&line) || line.ends_with(' ');
        if !line.is_empty() && !line.ends_with(' ') && !w.starts_with([',', '?', '!', '।', '.']) {
            line.push(' ')
        }
        if start {
            line.push_str(&cap(w))
        } else {
            line.push_str(w)
        }
        i += 1;
    }
    flush(&mut lines, &mut line);
    let result = lines.join("\n").trim().to_owned();
    if result.is_empty() {
        raw.into()
    } else {
        result
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn both_languages() {
        assert_eq!(
            structure("one two three four five"),
            "One, two, three, four, five."
        );
        assert_eq!(
            structure("one call Raj two buy milk three submit notes"),
            "1. Call Raj\n2. Buy milk\n3. Submit notes"
        );
        assert_eq!(structure("एक दुई तीन"), "एक, दुई, तीन।");
        assert_eq!(structure("we need to"), "We need to");
        assert_eq!(
            structure("first send the email second call the team"),
            "1. Send the email\n2. Call the team"
        );
        assert_eq!(
            structure("आजको काम पहिलो बजार जाने दोस्रो खाना बनाउने"),
            "आजको काम:\n1. बजार जाने\n2. खाना बनाउने"
        );
        assert_eq!(
            structure("hello comma how are you question mark new paragraph see you soon"),
            "Hello, how are you?\n\nSee you soon."
        );
        assert_eq!(
            structure("आज मौसम राम्रो छ नयाँ लाइन भोलि भेटौँला"),
            "आज मौसम राम्रो छ।\nभोलि भेटौँला"
        );
        assert_eq!(
            structure("my first day at the second office"),
            "My first day at the second office."
        );
    }
}
