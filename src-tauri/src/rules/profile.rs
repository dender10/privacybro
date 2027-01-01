//! Compiled only when the local profile changes. No user input is a regex.
mod context;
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
        context::filenames(text, &self.names, &mut ranges);
        context::greetings(text, &self.names, &mut ranges);
        context::fields(text, &self.names, &mut ranges);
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

    pub(crate) fn needs_retries(&self) -> bool {
        !self.profile.usernames.is_empty()
            || !self.profile.addresses.is_empty()
            || !self.profile.custom.is_empty()
    }

    fn insert(hits: &mut Vec<Detection>, mut mask: Detection) {
        // The general detector and profile can pad the same OCR word by
        // different amounts. Union its edges, never shrink a working mask.
        if let Some(existing) = hits.iter_mut().find(|m| {
            m.x <= mask.x && m.y <= mask.y && m.right >= mask.right && m.bottom >= mask.bottom
        }) {
            existing.tier = "high";
            return;
        }
        hits.retain(|m| {
            if m.continuation.is_some() {
                return true;
            }
            let overlap_x = m.right.min(mask.right).saturating_sub(m.x.max(mask.x));
            let overlap_y = m.bottom.min(mask.bottom).saturating_sub(m.y.max(mask.y));
            if matches!(m.kind, "handle" | "email" | "personal")
                && overlap_x * 5 >= (m.right - m.x).max(mask.right - mask.x) * 4
                && overlap_y * 4 >= (m.bottom - m.y).max(mask.bottom - mask.y) * 3
            {
                mask.x = mask.x.min(m.x);
                mask.y = mask.y.min(m.y);
                mask.right = mask.right.max(m.right);
                mask.bottom = mask.bottom.max(m.bottom);
                mask.tier = "high";
                if m.kind == "email" {
                    mask.kind = "email";
                }
                return false;
            }
            m.x < mask.x || m.y < mask.y || m.right > mask.right || m.bottom > mask.bottom
        });
        hits.push(mask);
    }

    // Supplementary OCR has no authority to create a general suggestion.
    // Require an exact profile pattern on the independent reread.
    pub(crate) fn add_retries(
        &self,
        rows: &[Vec<Word>],
        width: u32,
        height: u32,
        hits: &mut Vec<Detection>,
    ) {
        for words in rows {
            let line = OcrLine::from_words(words);
            for pattern in &self.patterns {
                for m in pattern.find_iter(&line.text) {
                    let mut mask = line.contact_mask(
                        &Contact {
                            span: m.range(),
                            kind: "personal",
                            tier: "high",
                        },
                        width,
                        height,
                    );
                    mask.value.clear();
                    Self::insert(hits, mask);
                }
            }
        }
    }

    // A narrow OCR seam can divide a username. Never join arbitrary words
    // in prose or accept a different character in an account identifier.
    fn split_handles(&self, words: &[Word], line: &OcrLine, spans: &mut Vec<Range<usize>>) {
        if self.profile.usernames.is_empty() || words.len() < 2 {
            return;
        }
        for (i, pair) in words.windows(2).enumerate() {
            let (a, b) = (&pair[0], &pair[1]);
            let labelled = i > 0
                && matches!(
                    words[i - 1]
                        .text
                        .trim_matches(|c: char| !c.is_alphanumeric())
                        .to_lowercase()
                        .as_str(),
                    "username" | "handle" | "login" | "нікнейм" | "користувач"
                );
            if !a.text.starts_with('@') && !labelled {
                continue;
            }
            let h = a.bottom.saturating_sub(a.y).max(6);
            if b.x.saturating_sub(a.right) > h / 3 || a.y.abs_diff(b.y) > h / 2 {
                continue;
            }
            let left = a.text.trim_start_matches('@');
            let right = b.text.trim_end_matches(['.', ',', ';', ')', '"']);
            if left.is_empty() || right.is_empty() {
                continue;
            }
            let joined = format!("{left}{right}");
            if joined.chars().count() >= 6
                && self
                    .profile
                    .usernames
                    .iter()
                    .any(|u| u.trim_start_matches('@').eq_ignore_ascii_case(&joined))
            {
                spans.push(line.word_range(i, i + 1));
            }
        }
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
            let mut spans = self.spans(&line.text);
            self.split_handles(&lines[i], line, &mut spans);
            for span in spans {
                Self::insert(hits, make(line, span));
            }
            // OCR can interleave a detached sidebar or line numbers. Only
            // paired fields may look past cells entirely left of their column.
            let Some(a) = lines[i].first() else { continue };
            let h = a.bottom.saturating_sub(a.y).max(8);
            let mut j = i + 1;
            if !self.names.is_empty() && line.text.contains([':', '=']) {
                while j < lines.len()
                    && j < i + 4
                    && lines[j]
                        .iter()
                        .all(|w| w.right.saturating_add(2 * h) < a.x && w.y.abs_diff(a.y) <= 3 * h)
                {
                    j += 1;
                }
            }
            let Some(next) = rows.get(j) else { continue };
            let Some(b) = lines[j].first() else { continue };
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
            let mut fields = Vec::new();
            context::fields(&joined, &self.names, &mut fields);
            for pair in fields.chunks_exact(2) {
                if pair[0].end <= cut && pair[1].start > cut {
                    let start = pair[1].start - cut - 1;
                    let end = pair[1].end - cut - 1;
                    Self::insert(hits, make(line, pair[0].clone()));
                    Self::insert(hits, make(next, start..end));
                }
            }
            if j != i + 1 {
                continue;
            }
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

    fn token(text: &str, x: u32, y: u32, w: u32) -> Word {
        Word {
            column: None,
            person: None,
            text: text.into(),
            conf: 94.,
            x,
            y,
            right: x + w,
            bottom: y + 16,
        }
    }

    #[test]
    fn file_components_and_adjacent_keys_preserve_offsets() {
        let m = names_only("Maya Reed");
        for (text, expected) in [
            ("📄 CV_Maya_Reed.pdf", vec!["Maya_Reed"]),
            (r"C:\team\Reed-Maya\cv.txt", vec!["Reed-Maya"]),
            ("folder/MAYA.REED.docx", vec!["MAYA.REED"]),
            (
                "{\"first_name_en\":\"Maya\",\r\n\"last_name_en\":\"Reed\"}",
                vec!["Maya", "Reed"],
            ),
            ("surname=Reed; givenName=Maya", vec!["Reed", "Maya"]),
        ] {
            let mut hits = Vec::new();
            m.add_text(text, &mut hits);
            let units: Vec<_> = text.encode_utf16().collect();
            let values: Vec<_> = hits
                .iter()
                .map(|hit| String::from_utf16(&units[hit.start..hit.end]).unwrap())
                .collect();
            assert_eq!(values, expected);
        }
        for input in [
            "Maya_Reed",
            "resume_Maya_Reeds.pdf",
            "resume_Amaya_Reed.pdf",
            "Maya_Other_Reed.doc",
            "first_name=Maya; last_name=Smith",
            "first_name=Maya\n\nlast_name=Reed",
            "firstName=Maya},{lastName=Reed",
            "first_name_en=Maya, last_name_fr=Reed",
            "lastName=Maya,firstName=Reed",
            "firstName=Maya, city=Oslo, lastName=Reed",
        ] {
            assert!(m.spans(input).is_empty(), "{input}");
        }
    }

    #[test]
    fn greetings_require_a_saved_vocative_and_salutation() {
        for (saved, input, wanted) in [
            ("Артем Левко", "Привіт, Артеме!", "Артеме"),
            ("Олена Коваль", "Вітаю, Олено, дякую.", "Олено"),
            ("Софія Мельник", "Добрий день, Софіє!", "Софіє"),
            ("Андрій Мороз", "Вітаємо, Андрію!", "Андрію"),
        ] {
            let m = names_only(saved);
            let hits = m.spans(input);
            assert_eq!(hits.len(), 1);
            assert_eq!(&input[hits[0].clone()], wanted);
        }
        let m = names_only("Артем Левко");
        for text in [
            "Привіт, Олексію!",
            "Артеме!",
            "Привіт, Артеменко!",
            "Артем",
            "Файл, Артеме!",
            "Привіт, Артеме Лан!",
        ] {
            assert!(m.spans(text).is_empty(), "{text}");
        }
    }

    #[test]
    fn name_keys_can_have_a_gutter_but_cannot_cross_columns() {
        let m = names_only("Артем Левко");
        for (x, expected) in [(150, 2), (360, 0)] {
            let lines = vec![
                vec![
                    token("“first_name_ukr\":", 150, 20, 117),
                    token("\"Артем\",", 272, 20, 53),
                ],
                vec![token("sidebar", 2, 40, 40)],
                vec![token("8", 62, 42, 9)],
                vec![
                    token("“last_name_ukr\":", x, 42, 108),
                    token("\"Левко\"", x + 114, 42, 50),
                ],
            ];
            let hits = detect_with(&lines, 700, 110, Some(&m));
            assert_eq!(hits.len(), expected);
            assert!(hits
                .iter()
                .all(|h| h.x >= 260 && h.tier == "high" && h.continuation.is_none()));
        }
    }

    #[test]
    fn handles_are_merged_without_promoting_other_accounts() {
        let m = Matcher::new(Profile {
            usernames: vec!["azure347".into()],
            ..Default::default()
        })
        .unwrap();
        let hits = detect_with(&[vec![token("@azure347", 30, 20, 95)]], 500, 90, Some(&m));
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].tier, "high");
        assert!(hits[0].x <= 26 && hits[0].right >= 129 && hits[0].bottom >= 40);
        for (label, tail, gap, expected) in [
            ("username:", "347.", 2, true),
            ("handle:", "348.", 2, false),
            ("login:", "3479", 2, false),
            ("group:", "347", 2, false),
            ("username:", "347.", 14, false),
        ] {
            let words = vec![
                token(label, 10, 10, 75),
                token("azure", 90, 10, 40),
                token(tail, 130 + gap, 10, 35),
            ];
            let hits = detect_with(&[words], 400, 60, Some(&m));
            assert_eq!(hits.iter().any(|h| h.kind == "personal"), expected);
        }
        let mut hits = Vec::new();
        m.add_retries(
            &[
                vec![token("azure348", 10, 10, 70)],
                vec![token("azure347", 10, 40, 70)],
            ],
            300,
            90,
            &mut hits,
        );
        assert_eq!(hits.len(), 1);
        assert!(hits[0].y >= 37);
    }

    #[test]
    fn overlapping_punctuation_cannot_clip_a_phone() {
        let m = Matcher::new(sample()).unwrap();
        let row = vec![
            token("0675550111", 10, 5, 115),
            token(",", 121, 5, 14),
            token("ok", 147, 5, 20),
        ];
        let hits = detect_with(&[row], 240, 60, Some(&m));
        assert!(hits.iter().any(|m| m.right >= 135 && m.right < 147));
    }

    #[test]
    fn date_needs_clock_evidence_and_does_not_override_a_saved_number() {
        let clock = vec![token("17:25", 60, 5, 45)];
        let duplicate = vec![token("24.07.07.2026", 10, 25, 95)];
        let m = Matcher::new(Profile::default()).unwrap();
        let rows = [clock, duplicate.clone()];
        assert!(detect_with(&rows, 180, 60, Some(&m)).is_empty());
        let joined = vec![token("17:25", 10, 10, 45), token("24.07.2026", 60, 10, 90)];
        assert!(detect_with(&[joined], 180, 60, Some(&m)).is_empty());
        let profile = Matcher::new(Profile {
            phones: vec!["2407072026".into()],
            ..Default::default()
        })
        .unwrap();
        assert!(detect_with(&rows, 180, 60, Some(&profile))
            .iter()
            .any(|h| h.tier != "low"));
        assert!(detect_with(&[duplicate], 180, 60, Some(&m))
            .iter()
            .any(|h| h.kind == "phone"));
    }
}
