//! Compiled only when the local profile changes. No user input is a regex.
mod variants;
use super::{contacts::Contact, text::TextMatch, Detection, OcrLine, Word};
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::ops::Range;

#[derive(Default, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct Profile {
    pub names: Vec<String>,
    pub phones: Vec<String>,
    pub addresses: Vec<String>,
    pub usernames: Vec<String>,
    pub custom: Vec<String>,
    pub general_names: bool,
}

pub(crate) struct Matcher {
    pub profile: Profile,
    patterns: Vec<Regex>,
    names: Vec<variants::Name>,
}

fn phone(value: &str) -> Result<String, &'static str> {
    if !value
        .chars()
        .all(|c| c.is_ascii_digit() || c.is_whitespace() || "+().-–".contains(c))
    {
        return Err("invalid_phone");
    }
    let digits: String = value.chars().filter(char::is_ascii_digit).collect();
    if !(7..=15).contains(&digits.len()) {
        return Err("invalid_phone");
    }
    let sep = r"[\s().–-]*";
    let groups = digits.chars().map(|c| c.to_string()).collect::<Vec<_>>();
    let formatted = if digits.len() == 12 && digits.starts_with("380") {
        format!("(?:3{sep}8{sep})?{}", groups[2..].join(sep))
    } else if digits.len() == 10 && digits.starts_with('0') {
        format!("(?:3{sep}8{sep})?{}", groups.join(sep))
    } else {
        groups.join(sep)
    };
    Ok(format!(r"(?:\+[\p{{Zs}}]*)?\(?\b{formatted}\b"))
}

fn literal(value: &str, handle: bool) -> String {
    let value = if handle {
        value.trim_start_matches('@')
    } else {
        value
    };
    let mut pattern = String::from("(?i)");
    if handle {
        pattern.push_str("@?");
    }
    if value.starts_with(|c: char| c.is_alphanumeric() || c == '_') {
        pattern.push_str(r"\b");
    }
    let mut space = false;
    for (i, c) in value.chars().enumerate() {
        if handle && i > 0 {
            pattern.push_str(r"(?:[ \t]*(?:\r\n|[\r\n])[ \t]*)?");
        }
        if c.is_whitespace() {
            if !space {
                pattern.push_str(r"\s+");
            }
        } else {
            match c {
                '’' | 'ʼ' | '\'' => pattern.push_str("['’ʼ]"),
                '-' | '‑' | '–' => pattern.push_str("[-‑–]"),
                _ => pattern.push_str(&regex::escape(&c.to_string())),
            }
        }
        space = c.is_whitespace();
    }
    if value.ends_with(|c: char| c.is_alphanumeric() || c == '_') {
        pattern.push_str(r"\b");
    }
    pattern
}

fn one_line_break(s: &str) -> bool {
    let mut breaks = 0;
    let mut last_cr = false;
    for c in s.chars() {
        if matches!(c, '\n' | '\r' | '\u{2028}' | '\u{2029}') && !(last_cr && c == '\n') {
            breaks += 1;
        }
        last_cr = c == '\r';
    }
    breaks <= 1
}

// Only reorder an unambiguous street and a complete house number.
fn address(value: &str) -> String {
    let plain = literal(value, false);
    let fields: Vec<_> = value.split_whitespace().collect();
    if fields.len() < 2 {
        return plain;
    }
    let is_number = |s: &str| s.chars().all(|c| c.is_ascii_digit()) && s.len() <= 6;
    let (number, words) = if is_number(fields[0]) {
        (fields[0], &fields[1..])
    } else if is_number(fields[fields.len() - 1]) {
        (fields[fields.len() - 1], &fields[..fields.len() - 1])
    } else {
        return plain;
    };
    let street = words.join(" ");
    let street = street.trim_matches(',').trim();
    if street.chars().filter(|c| c.is_alphabetic()).count() < 4
        || street.chars().any(char::is_numeric)
    {
        return plain;
    }
    let name = literal(street, false);
    let join = r"(?:\s*,\s*|\s+)";
    let house = format!(r"(?:(?:буд(?:инок)?\.?|house|no\.)\s*|[№#]\s*)?{number}\b");
    format!(r"(?i)(?:{plain}|{name}{join}{house}|\b{house}{join}{name})")
}

impl Matcher {
    pub fn new(profile: Profile) -> Result<Self, &'static str> {
        let mut patterns = Vec::new();
        let mut names = Vec::new();
        for (group, entries) in [
            &profile.names,
            &profile.phones,
            &profile.addresses,
            &profile.usernames,
            &profile.custom,
        ]
        .iter()
        .enumerate()
        {
            for value in entries.iter() {
                if patterns.len() >= 64
                    || value.chars().count() > 160
                    || value.trim() != value
                    || value.chars().any(char::is_control)
                    || !value.chars().any(char::is_alphanumeric)
                {
                    return Err("invalid_profile");
                }
                if group == 0 {
                    if let Some(n) = variants::Name::parse(value) {
                        names.push(n);
                    }
                }
                let source = if group == 2 {
                    address(value)
                } else if group == 1 {
                    phone(value)?
                } else {
                    literal(value, group == 3)
                };
                patterns.push(Regex::new(&source).map_err(|_| "invalid_profile")?);
            }
        }
        Ok(Self {
            profile,
            patterns,
            names,
        })
    }

    fn spans(&self, text: &str) -> Vec<Range<usize>> {
        let mut ranges: Vec<_> = self
            .patterns
            .iter()
            .flat_map(|re| re.find_iter(text).map(|m| m.range()))
            .collect();
        variants::names(text, &self.names, &mut ranges);
        ranges.retain(|r| one_line_break(&text[r.clone()]));
        ranges.sort_unstable_by_key(|r| r.start);
        let mut result: Vec<Range<usize>> = Vec::new();
        for span in ranges {
            if let Some(last) = result.last_mut().filter(|last| span.start < last.end) {
                last.end = last.end.max(span.end);
            } else {
                result.push(span);
            }
        }
        result
    }

    pub fn add_text(&self, text: &str, hits: &mut Vec<TextMatch>) {
        let mut byte = 0;
        let mut units = 0;
        for span in self.spans(text) {
            let start = units + text[byte..span.start].encode_utf16().count();
            units = start + text[span.clone()].encode_utf16().count();
            byte = span.end;
            hits.push(TextMatch {
                start,
                end: units,
                kind: "personal",
                tier: "high",
            });
        }
        // Prefer the profile on exact duplicate ranges, keep broader structured masks.
        hits.sort_by_key(|h| (h.start, h.end, h.kind != "personal"));
        hits.dedup_by_key(|h| (h.start, h.end));
    }

    pub(super) fn add_image(
        &self,
        lines: &[Vec<Word>],
        width: u32,
        height: u32,
        hits: &mut Vec<Detection>,
    ) {
        if self.patterns.is_empty() {
            return;
        }
        let rows: Vec<_> = lines
            .iter()
            .map(|words| OcrLine::from_words(words))
            .collect();
        let make = |line: &OcrLine, span| {
            let mut mask = line.contact_mask(
                &Contact {
                    span,
                    kind: "personal",
                    tier: "high",
                },
                width,
                height,
            );
            mask.value.clear();
            mask
        };
        for (i, line) in rows.iter().enumerate() {
            for span in self.spans(&line.text) {
                let mask = make(line, span);
                if let Some(existing) = hits.iter_mut().find(|m| {
                    m.x <= mask.x
                        && m.y <= mask.y
                        && m.right >= mask.right
                        && m.bottom >= mask.bottom
                }) {
                    existing.tier = "high";
                } else {
                    hits.retain(|m| {
                        m.continuation.is_some()
                            || m.x < mask.x
                            || m.y < mask.y
                            || m.right > mask.right
                            || m.bottom > mask.bottom
                    });
                    hits.push(mask);
                }
            }
            // Only bridge successive aligned rows with ordinary line spacing.
            let Some(next) = rows.get(i + 1) else {
                continue;
            };
            let (Some(a), Some(b)) = (lines[i].first(), lines[i + 1].first()) else {
                continue;
            };
            let h = a.bottom.saturating_sub(a.y).max(8);
            if a.column.is_some()
                || b.column.is_some()
                || b.y <= a.y + h / 2
                || b.y > a.bottom + h * 2
                || a.x.abs_diff(b.x) > h * 3
            {
                continue;
            }
            let cut = line.text.len();
            let joined = format!("{}\n{}", line.text, next.text);
            for span in self.spans(&joined) {
                if span.start >= cut || span.end <= cut + 1 {
                    continue;
                }
                let mut mask = make(line, span.start..cut);
                let tail = make(next, 0..span.end - cut - 1);
                mask.continuation = Some(super::Continuation {
                    x: tail.x,
                    y: tail.y,
                    right: tail.right,
                    bottom: tail.bottom,
                });
                hits.push(mask);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{rules::detect_with, text_scan::TextScanner, worker::Scanner};

    fn sample() -> Profile {
        Profile {
            names: vec!["Іра Лук’яненко".into(), "Maya Reed".into()],
            phones: vec!["+380 67 555 01 11".into()],
            usernames: vec!["@blue_sky".into()],
            addresses: vec!["15 Cedar Lane".into()],
            custom: vec!["C++".into(), "[abc]".into()],
            ..Default::default()
        }
    }

    #[test]
    fn multilingual_boundaries_and_positions() {
        let p = Matcher::new(sample()).unwrap();
        let s="🌿 ІРА ЛУК'ЯНЕНКО\r\nMaya   Reed, not Maya Reeds. 15 CEDAR LANE. @blue_sky blue_sky2 C++ [abc] abc\n(067)555-01-11 +380675550111";
        let mut hits = vec![];
        p.add_text(s, &mut hits);
        let units = s.encode_utf16().collect::<Vec<_>>();
        let substrings: Vec<_> = hits
            .iter()
            .map(|m| String::from_utf16(&units[m.start..m.end]).unwrap())
            .collect();
        assert_eq!(
            substrings,
            [
                "ІРА ЛУК'ЯНЕНКО",
                "Maya   Reed",
                "15 CEDAR LANE",
                "@blue_sky",
                "C++",
                "[abc]",
                "(067)555-01-11",
                "+380675550111"
            ]
        );
        assert_eq!(p.spans("Maya Reed, Maya Reed").len(), 2);
    }

    #[test]
    fn name_opt_in_preserves_structured_text() {
        let t = TextScanner::default();
        let s = "Name: Alice Morgan\nMail: person@example.org\nMaya Reed";
        let p = Matcher::new(sample()).unwrap();
        let hits = t.scan_profile(s, &p);
        assert!(!t.loaded());
        assert!(hits.iter().all(|m| m.kind != "name"));
        assert!(hits.iter().any(|m| m.kind == "email"));
        assert!(hits.iter().any(|m| m.kind == "personal"));
        let on = Matcher::new(Profile {
            general_names: true,
            ..sample()
        })
        .unwrap();
        let hits = t.scan_profile(s, &on);
        assert!(hits.iter().any(|m| m.kind == "name"));
        assert!(hits.iter().any(|m| m.kind == "personal"));
    }

    #[test]
    fn repeated_image_names_have_separate_padded_masks() {
        let words = |y| {
            ["Send", "Maya", "Reed", "now"]
                .iter()
                .enumerate()
                .map(|(i, t)| {
                    let x = 10 + i as u32 * 55;
                    Word {
                        column: None,
                        person: None,
                        text: t.to_string(),
                        conf: 90.,
                        x,
                        y,
                        right: x + 46,
                        bottom: y + 16,
                    }
                })
                .collect::<Vec<_>>()
        };
        let p = Matcher::new(sample()).unwrap();
        let hits = detect_with(&[words(10), words(60)], 250, 100, Some(&p));
        assert_eq!(hits.len(), 2);
        assert!(hits.iter().all(|m| m.kind == "personal"
            && m.tier == "high"
            && m.x > 56
            && m.x < 65
            && m.right > 166
            && m.right < 175));
    }

    #[test]
    fn personal_ocr_round_trip_without_person_model() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap();
        let fixture = std::process::Command::new(root.join(".venv/Scripts/python.exe"))
            .current_dir(root.join("worker"))
            .args([
                "-B",
                "-c",
                "import sys,test_ocr;sys.stdout.buffer.write(test_ocr.contacts('en'))",
            ])
            .output()
            .unwrap();
        assert!(fixture.status.success());
        let p = Matcher::new(Profile {
            names: vec!["Alice Morgan".into()],
            ..Default::default()
        })
        .unwrap();
        let scanner = Scanner::default();
        let scan = scanner
            .scan_profile(fixture.stdout.clone(), Some(&p))
            .unwrap();
        assert_eq!(scan.ner, "idle");
        assert_eq!(scan.ner_ms, 0);
        assert!(scan.masks.iter().any(|m| m.kind == "personal"));
        assert!(scan
            .masks
            .iter()
            .all(|m| !matches!(m.kind, "name" | "credit")));
        assert!(scan.masks.iter().any(|m| m.kind == "email"));
        let on = Matcher::new(Profile {
            general_names: true,
            ..Default::default()
        })
        .unwrap();
        let scan = scanner.scan_profile(fixture.stdout, Some(&on)).unwrap();
        assert_eq!(scan.ner, "model");
        assert!(scan.masks.iter().any(|m| m.kind == "name"));
    }

    fn names_only(value: &str) -> Matcher {
        Matcher::new(Profile {
            names: vec![value.into()],
            ..Default::default()
        })
        .unwrap()
    }

    #[test]
    fn personal_variants_require_both_components() {
        let p = names_only("Sofia Lambert");
        for s in [
            "Lambert Sofia",
            "Lambert, SOFIA",
            "S. Lambert",
            "S.Lambert",
            "Sofia\r\nLambert",
            "Sofia Lamberr",
            "Sofia Lambеrt",
            "S0fia Lambert",
        ] {
            assert_eq!(p.spans(s), vec![0..s.len()], "{s}");
        }
        for s in [
            "Lambert",
            "L. Lambert",
            "S Lambert",
            "s.lambertson",
            "Sofia Lambertson",
            "Sofia Lambers",
            "Maria Lambert",
            "Sofia\n\nLambert",
            "Sofia | Lambert",
            "S0fia Lamberr",
        ] {
            assert!(p.spans(s).is_empty(), "{s}");
        }
    }

    #[test]
    fn romanization_works_with_only_one_script_saved() {
        for (ua, en) in [
            ("Олексій Коваль", "Oleksii Koval"),
            ("Юлія Згурська", "Yuliia Zghurska"),
            ("Євген Шевченко", "Yevhen Shevchenko"),
            ("Ярина Щербак", "Yaryna Shcherbak"),
        ] {
            assert_eq!(names_only(ua).spans(en), vec![0..en.len()]);
            assert_eq!(names_only(en).spans(ua), vec![0..ua.len()]);
        }
        assert!(names_only("Sofia Lambert")
            .spans("Софія Петренко")
            .is_empty());
    }

    #[test]
    fn inflections_are_limited_to_saved_pairs() {
        for (saved, examples) in [
            (
                "Іван Петренко",
                ["Івана Петренка", "Іванові Петренку", "Іваном Петренком"],
            ),
            (
                "Софія Коваль",
                ["Софії Коваль", "Софію Коваль", "Софією Коваль"],
            ),
            (
                "Олена Луцька",
                ["Олени Луцької", "Олені Луцькій", "Оленою Луцькою"],
            ),
        ] {
            let p = names_only(saved);
            for s in examples {
                assert_eq!(p.spans(s), vec![0..s.len()], "{s}");
            }
        }
        let p = names_only("Іван Петренко");
        for s in [
            "Івана Петренком",
            "Івана Петренська",
            "Петра Петренка",
            "Івана",
        ] {
            assert!(p.spans(s).is_empty(), "{s}");
        }
    }

    #[test]
    fn address_and_split_fields_require_exact_identifiers() {
        let p = Matcher::new(sample()).unwrap();
        for s in [
            "Cedar Lane, 15",
            "Cedar Lane буд. 15",
            "15\nCedar Lane",
            "Cedar Lane, house 15",
            "@blue_\r\nsky",
            "06755\n50111",
        ] {
            assert_eq!(p.spans(s), vec![0..s.len()], "{s}");
        }
        for s in [
            "Cedar Lane 151",
            "Cedar Lane 15A",
            "Cedar Road 15",
            "Cedar Lane\n\n15",
            "blue_\nsky2",
            "blue_\n\nsky",
            "06755\n50112",
        ] {
            assert!(p.spans(s).is_empty(), "{s}");
        }
    }

    #[test]
    fn multiline_ocr_uses_two_separate_rectangles_and_respects_gutters() {
        let p = names_only("Sofia Lambert");
        let word = |s: &str, x, y| Word {
            column: None,
            person: None,
            text: s.into(),
            conf: 98.,
            x,
            y,
            right: x + 73,
            bottom: y + 17,
        };
        for (x, y, expected) in [
            (33, 39, true),
            (240, 39, false),
            (33, 140, false),
            (31, 11, false),
        ] {
            let lines = vec![vec![word("Sofia", 30, 10)], vec![word("Lambert", x, y)]];
            let mut hits = vec![];
            p.add_image(&lines, 400, 200, &mut hits);
            assert_eq!(hits.len(), usize::from(expected));
            if expected {
                let first = &hits[0];
                let last = first.continuation.as_ref().unwrap();
                assert!(
                    first.y <= 10
                        && first.bottom >= 27
                        && first.bottom < last.y
                        && last.y <= 39
                        && last.bottom >= 56
                );
            }
        }
    }
}
