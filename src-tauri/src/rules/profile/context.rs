//! Context needed to recognize a saved pair outside ordinary prose.
use super::variants::Name;
use regex::Regex;
use std::{ops::Range, sync::LazyLock};

pub(super) fn filenames(text: &str, names: &[Name], out: &mut Vec<Range<usize>>) {
    if names.is_empty() || !text.contains(['.', '/', '\\']) {
        return;
    }
    // Require an actual path component or filename. Avoid treating an
    // arbitrary variable like customer_first_last as a document.
    static FILE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?i)([\p{L}\p{N}_.'’ʼ-]+)(?:\.[a-z][a-z0-9]{0,8}\b|[/\\])").unwrap()
    });
    static PART: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"[\p{L}\p{N}]+(?:['’ʼ][\p{L}]+)*").unwrap());
    for cap in FILE.captures_iter(text) {
        let stem = cap.get(1).unwrap();
        let mut parts = PART.find_iter(stem.as_str()).peekable();
        while let Some(a) = parts.next() {
            let Some(b) = parts.peek() else { break };
            if names
                .iter()
                .any(|n| n.exact(a.as_str(), b.as_str()) || n.exact(b.as_str(), a.as_str()))
            {
                out.push(stem.start() + a.start()..stem.start() + b.end());
                parts.next();
            }
        }
    }
}

pub(super) fn greetings(text: &str, names: &[Name], out: &mut Vec<Range<usize>>) {
    if names.is_empty() || !text.contains([',', '!', '?']) {
        return;
    }
    // A bare first name is ambiguous. Require a direct salutation and
    // the inflected form of the given name from a saved Ukrainian pair.
    static SALUTATION: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(
        r"(?i)\b(?:привіт|вітаю|вітаємо|добридень|добр(?:ий[ \t]+(?:день|вечір|ранок)|ого[ \t]+(?:дня|вечора|ранку)))[ \t]*,[ \t]*([\p{L}’'ʼ-]+)[ \t]*[!,?.]"
    ).unwrap()
    });
    for cap in SALUTATION.captures_iter(text) {
        let word = cap.get(1).unwrap();
        if word.as_str().starts_with(char::is_uppercase)
            && names.iter().any(|n| n.vocative(word.as_str()))
        {
            out.push(word.range());
        }
    }
}

// Pair adjacent fields, including snake_case, camelCase and locale suffixes.
// Return only value ranges. A key, another record or an unrelated column
// must never become a bridge between two names.
pub(super) fn fields(text: &str, names: &[Name], out: &mut Vec<Range<usize>>) {
    if names.is_empty() || !text.contains([':', '=']) {
        return;
    }
    static FIELD: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(
        r#"(?i)\b(first[_ -]?name|given[_ -]?name|last[_ -]?name|family[_ -]?name|surname|ім['’ʼ]я|прізвище)(?:[_-]([a-z]{2,3}))?\b["'”]?[ \t]*[:=][ \t]*["'“]?([\p{L}]+(?:[’'ʼ-][\p{L}]+)*)\b"#
    ).unwrap()
    });
    let mut prev: Option<(bool, String, regex::Match<'_>)> = None;
    for cap in FIELD.captures_iter(text) {
        let key = cap[1].to_lowercase();
        let given = key.starts_with("first") || key.starts_with("given") || key.starts_with("ім");
        let locale = cap
            .get(2)
            .map_or(String::new(), |s| s.as_str().to_ascii_lowercase());
        let value = cap.get(3).unwrap();
        if let Some((was_given, lang, earlier)) = prev {
            let gap = &text[earlier.end()..cap.get(0).unwrap().start()];
            if was_given != given
                && lang == locale
                && gap.len() <= 64
                && super::one_line_break(gap)
                && gap
                    .chars()
                    .all(|c| c.is_whitespace() || "\"'“”,;".contains(c))
                && names.iter().any(|n| {
                    if given {
                        n.exact(value.as_str(), earlier.as_str())
                    } else {
                        n.exact(earlier.as_str(), value.as_str())
                    }
                })
            {
                out.extend([earlier.range(), value.range()]);
                prev = None;
                continue;
            }
        }
        prev = Some((given, locale, value));
    }
}
