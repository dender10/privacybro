//! Recover damaged copies only after all ordinary detections are final.
use super::{contacts::DATE, Detection, Field, OcrLine, Word};
use regex::Regex;
use std::{collections::HashSet, sync::LazyLock};

// A missing @ or domain dot can leave a single address-like token.
static MAIL: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"[\p{L}0-9_%+-]+(?:[.@][\p{L}0-9_%+-]+)+").unwrap());
// Allow an uncertain glyph inside a group of digits. The input already
// has barrier characters in place of IPv4 addresses and banking fields.
static NUMBER: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?:\+\s*|\()?[0-9@](?:[ ()./–—‑−-]{0,5}[0-9]|[A-Za-zХх?]){7,14}\b").unwrap()
});

fn normalized(kind: &str, text: &str) -> String {
    if kind == "email" {
        return text.split_whitespace().collect::<String>().to_lowercase();
    }
    let text = text.replace(['Х', 'х'], "X").replacen('@', "0", 1);
    let digits: String = super::phone_text(&text)
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '?')
        .collect();
    // Compare North American and Ukrainian international/local spellings.
    match digits.len() {
        11 if digits.starts_with('1') => digits[1..].to_owned(),
        12 if digits.starts_with("380") => digits[2..].to_owned(),
        _ => digits,
    }
}

#[derive(Default)]
pub(super) struct Candidates(Vec<Detection>);

impl Candidates {
    pub(super) fn collect(
        &mut self,
        ocr: &OcrLine<'_>,
        phones: &str,
        field_at: impl Fn(usize) -> Field,
        width: u32,
        height: u32,
    ) {
        let line = ocr.text.as_str();
        for (kind, pattern, input) in [("email", &*MAIL, line), ("phone", &*NUMBER, phones)] {
            for m in pattern.find_iter(input) {
                let text = m.as_str();
                if kind == "phone" {
                    let field = field_at(m.start());
                    // A rounded zero can become @ in a numeric field.
                    // Require an explicit phone label and a matching seed.
                    let leading_zero = text.starts_with('@');
                    if (leading_zero && field != Field::Phone)
                        || text.bytes().filter(u8::is_ascii_digit).count()
                            + usize::from(leading_zero)
                            < 8
                        || text.chars().filter(|c| c.is_alphabetic()).count() > 2
                        || DATE.is_match(text)
                        || input[..m.start()].ends_with(char::is_alphanumeric)
                        || input[..m.start()].ends_with("::")
                        || !matches!(field, Field::Phone | Field::Unknown)
                    {
                        continue;
                    }
                } else if text.len() > 254
                    || text.chars().count() < 7
                    || !text.chars().any(char::is_alphabetic)
                {
                    continue;
                }
                let mut words = ocr.words_in(m.range());
                let Some(first) = words.next() else { continue };
                let mut d = Detection {
                    kind,
                    tier: "low",
                    value: line[m.range()].to_owned(),
                    continuation: None,
                    x: first.x.saturating_sub(4),
                    y: first.y.saturating_sub(3),
                    right: (first.right + 4).min(width),
                    bottom: (first.bottom + 3).min(height),
                };
                for word in words {
                    d.y = d.y.min(word.y.saturating_sub(3));
                    d.right = d.right.max((word.right + 4).min(width));
                    d.bottom = d.bottom.max((word.bottom + 3).min(height));
                }
                self.0.push(d);
            }
        }
    }

    pub(super) fn append(self, found: &mut Vec<Detection>, order_cells: &[&Word]) {
        // Snapshot the strong values. An unchecked guess cannot seed another.
        let mut seeds = HashSet::new();
        for d in found
            .iter()
            .filter(|d| d.tier != "low" && matches!(d.kind, "phone" | "email"))
        {
            let key = normalized(d.kind, &d.value);
            if (7..=254).contains(&key.len()) {
                seeds.insert((d.kind, key));
            }
        }
        for d in self.0 {
            let x = (d.x + d.right) / 2;
            let y = (d.y + d.bottom) / 2;
            let inside = |l, t, r, b| (l..r).contains(&x) && (t..b).contains(&y);
            if order_cells
                .iter()
                .any(|c| inside(c.x, c.y, c.right, c.bottom))
                || found.iter().any(|a| {
                    inside(a.x, a.y, a.right, a.bottom)
                        || a.continuation
                            .as_ref()
                            .is_some_and(|c| inside(c.x, c.y, c.right, c.bottom))
                })
            {
                continue;
            }
            let value = normalized(d.kind, &d.value);
            if seeds
                .iter()
                .any(|(kind, key)| *kind == d.kind && similar(key, &value))
            {
                found.push(d);
            }
        }
    }
}

// Levenshtein distance on Unicode characters. Each row describes the cost
// of changing the current prefix of a into each prefix of b.
pub(super) fn similar(a: &str, b: &str) -> bool {
    if a == b {
        return false;
    }
    let b: Vec<_> = b.chars().collect();
    let length = a.chars().count();
    let shorter = length.min(b.len());
    let limit = if shorter >= 6 { 2 } else { 1 };
    if length.abs_diff(b.len()) > limit {
        return false;
    }
    let mut row: Vec<_> = (0..=b.len()).collect();
    for (i, ch) in a.chars().enumerate() {
        let mut diagonal = row[0];
        row[0] = i + 1;
        for (j, &other) in b.iter().enumerate() {
            let previous = row[j + 1];
            row[j + 1] = (diagonal + usize::from(ch != other)).min(previous.min(row[j]) + 1);
            diagonal = previous;
        }
        if row.iter().all(|&cost| cost > limit) {
            return false;
        }
    }
    row[b.len()] <= limit
}
