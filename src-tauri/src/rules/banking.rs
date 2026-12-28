//! Local recognition only. A failed check digit can be an OCR error.
use super::{Field, LazyLock, Regex};
use std::ops::Range;

pub(super) struct Match {
    pub span: Range<usize>,
    pub kind: &'static str,
    pub tier: &'static str,
    pub display: String,
}

static PREFIX: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)\b[a-z]{2}[\p{Zs}-]?[0-9]{2}").unwrap());
// Only consider document-shaped tokens beside an explicit document label.
static DOCUMENT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"\b(?:[A-Za-zА-Яа-яІіЇїЄєҐґ]{1,2}[ -]?[0-9]{6,8}|[0-9]{3}[ -]?[0-9]{3}[ -]?[0-9]{3}|[0-9]{8})\b",
    )
    .unwrap()
});
static PAN: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
    r"\b(?:[0-9]{4}(?:[\p{Zs}‑–-]+[0-9]{4}){3}(?:[\p{Zs}‑–-]+[0-9]{1,3})?|[0-9]{4}[\p{Zs}‑–-]+[0-9]{6}[\p{Zs}‑–-]+[0-9]{4,5}|[0-9]{13,19})\b"
).unwrap()
});

// A compact card can split at an arbitrary digit. Recombine only close,
// aligned numeric fragments with a valid checksum, never two full phones.
pub(super) fn split_card(a: &super::Word, b: &super::Word) -> bool {
    let h = (a.bottom - a.y).min(b.bottom - b.y);
    if a.right.abs_diff(b.x) > h / 2
        || a.y.abs_diff(b.y) > h / 3
        || !(13..=19).contains(&(a.text.len() + b.text.len()))
        || a.text.len().min(b.text.len()) >= 9
        || !a
            .text
            .bytes()
            .chain(b.text.bytes())
            .all(|c| c.is_ascii_digit())
    {
        return false;
    }
    luhn(&format!("{}{}", a.text, b.text))
}

fn luhn(number: &str) -> bool {
    number
        .bytes()
        .rev()
        .enumerate()
        .map(|(i, b)| {
            let n = u32::from(b - b'0');
            if i % 2 == 0 {
                n
            } else if n >= 5 {
                2 * n - 9
            } else {
                2 * n
            }
        })
        .sum::<u32>()
        % 10
        == 0
}

fn mod97(code: &str) -> bool {
    let mut rem = 0u32;
    for c in code[4..].bytes().chain(code[..4].bytes()) {
        rem = if c.is_ascii_digit() {
            rem * 10 + u32::from(c - b'0')
        } else {
            rem * 100 + u32::from(c - b'A') + 10
        } % 97;
    }
    rem == 1
}

// Lengths for common layouts also allow recovery when OCR damages a digit.
// Other countries can be recognized via the checksum.
fn length(country: &str) -> Option<usize> {
    Some(match country {
        "NO" => 15,
        "BE" => 16,
        "DK" | "FI" | "NL" => 18,
        "AT" | "EE" | "LT" | "LU" => 20,
        "CH" | "HR" | "LV" => 21,
        "DE" | "GB" | "IE" | "BG" => 22,
        "ES" | "RO" | "SE" | "SK" | "CZ" | "MD" => 24,
        "PT" => 25,
        "PL" | "TR" | "IS" => 26,
        "FR" | "IT" | "GR" => 27,
        "HU" | "CY" => 28,
        "UA" => 29,
        _ => return None,
    })
}

pub(super) fn document_key(raw: &str) -> String {
    raw.replace([' ', '-', '‑', '–'], "").to_uppercase()
}

fn item(span: Range<usize>, kind: &'static str, tier: &'static str, code: &str) -> Match {
    Match {
        span,
        kind,
        tier,
        display: format!("•••• {}", &code[code.len() - 4..]),
    }
}

pub(super) fn find(
    line: &str,
    emails: &super::contacts::Emails<'_>,
    field_at: impl Fn(usize) -> Field,
) -> Vec<Match> {
    let mut out: Vec<Match> = Vec::new();
    for prefix in PREFIX.find_iter(line) {
        let start = prefix.start();
        if out.iter().any(|m| m.span.contains(&start)) {
            continue;
        }
        // A pasted line may contain thousands of short codes. Only inspect
        // the four-byte suffix instead of lowercasing the entire prefix.
        let label = line[..start].trim_end_matches([' ', ':', '=']);
        let labelled = label
            .get(label.len().saturating_sub(4)..)
            .is_some_and(|s| s.eq_ignore_ascii_case("iban"))
            || field_at(start) == Field::Iban;
        let country = line[start..]
            .chars()
            .take(2)
            .collect::<String>()
            .to_ascii_uppercase();
        if !country.is_ascii()
            || (!labelled
                && length(&country).is_none()
                && !matches!(
                    country.as_str(),
                    "AD" | "AE"
                        | "AL"
                        | "AZ"
                        | "BA"
                        | "BH"
                        | "BR"
                        | "BY"
                        | "CR"
                        | "DO"
                        | "EG"
                        | "FO"
                        | "GE"
                        | "GI"
                        | "GL"
                        | "GT"
                        | "IL"
                        | "IQ"
                        | "JO"
                        | "KW"
                        | "KZ"
                        | "LB"
                        | "LC"
                        | "LI"
                        | "LY"
                        | "MC"
                        | "ME"
                        | "MK"
                        | "MR"
                        | "MT"
                        | "MU"
                        | "OM"
                        | "PK"
                        | "PS"
                        | "QA"
                        | "RS"
                        | "SA"
                        | "SC"
                        | "SD"
                        | "SI"
                        | "SM"
                        | "ST"
                        | "SV"
                        | "TL"
                        | "TN"
                        | "VA"
                        | "VG"
                        | "XK"
                ))
        {
            continue;
        }
        // In a labelled UA field, OCR can duplicate a glyph in a run of zeros.
        // Cover all printed groups, stopping before a new word or long number.
        if country == "UA"
            && (labelled
                || line[start..]
                    .split_whitespace()
                    .next()
                    .is_some_and(|s| (27..=31).contains(&s.len())))
        {
            let mut end = start;
            let mut size = 0;
            for token in line[start..].split_whitespace().take(10) {
                let part = token.trim_end_matches([',', ';', ')', '.']);
                let numbers = if end == start { &part[2..] } else { part };
                if part.is_empty()
                    || !numbers.bytes().all(|c| c.is_ascii_digit())
                    || (end != start && part.len() > 6)
                    || size + part.len() > 31
                {
                    break;
                }
                let Some(offset) = line[end..].find(part) else {
                    break;
                };
                end += offset + part.len();
                size += part.len();
                if part.len() != token.len() || size == 29 {
                    break;
                }
            }
            if (27..=31).contains(&size) && size != 29 && !emails.overlaps(start, end) {
                let compact: String = line[start..end]
                    .chars()
                    .filter(char::is_ascii_alphanumeric)
                    .collect();
                out.push(item(start..end, "iban", "medium", &compact));
                continue;
            }
        }
        let mut code = String::new();
        let mut best = None;
        for (off, c) in line[start..].char_indices().take(52) {
            if c.is_whitespace() || matches!(c, '-' | '‑' | '–') {
                continue;
            }
            if !c.is_ascii_alphanumeric() || code.len() == 34 {
                break;
            }
            code.push(c.to_ascii_uppercase());
            if code.len() < 15 {
                continue;
            }
            let expected = length(&country);
            let end = start + off + 1;
            if line[end..].starts_with(char::is_alphanumeric) {
                continue;
            }
            let valid = mod97(&code);
            if valid && expected.is_none_or(|n| n == code.len()) {
                best = Some(item(start..end, "iban", "high", &code));
                break;
            }
            let numeric = code[4..].bytes().all(|b| b.is_ascii_digit());
            if (expected == Some(code.len())
                && (numeric
                    || labelled
                    || code[4..].bytes().filter(u8::is_ascii_digit).count() >= 10))
                || (labelled && numeric)
            {
                best = Some(item(start..end, "iban", "medium", &code));
            }
            if expected.is_some_and(|n| code.len() >= n) {
                break;
            }
        }
        if let Some(m) = best {
            if !emails.overlaps(start, m.span.end) {
                out.push(m)
            }
        }
    }
    for m in DOCUMENT.find_iter(line) {
        let kind = match field_at(m.start()) {
            Field::Passport => "passport",
            Field::Identity => "identity",
            _ => continue,
        };
        if emails.overlaps(m.start(), m.end())
            || out
                .iter()
                .any(|a| a.span.start < m.end() && m.start() < a.span.end)
        {
            continue;
        }
        // A small passport prefix can be misread as two digits.
        let digits: String = m.as_str().chars().filter(char::is_ascii_digit).collect();
        let tier = if m.as_str().len() == 8 && digits.len() == 8 {
            "medium"
        } else {
            "high"
        };
        out.push(item(m.range(), kind, tier, &digits));
    }
    for m in PAN.find_iter(line) {
        if emails.overlaps(m.start(), m.end())
            || out
                .iter()
                .any(|a| a.span.start < m.end() && m.start() < a.span.end)
        {
            continue;
        }
        let before = line[..m.start()].trim_end();
        if before.ends_with(['+', '.', '/']) {
            continue;
        }
        let label = before
            .trim_end_matches([' ', ':', '=', '#', '№'])
            .split_whitespace()
            .last()
            .unwrap_or("")
            .to_lowercase();
        let field = field_at(m.start());
        if matches!(
            field,
            Field::Order | Field::Phone | Field::Network | Field::Tax
        ) {
            continue;
        }
        let labelled = field == Field::Card
            || matches!(
                label.as_str(),
                "card" | "pan" | "картка" | "картки" | "картку" | "visa" | "mastercard"
            );
        if matches!(
            label.as_str(),
            "phone" | "tel" | "тел" | "телефон" | "id" | "order" | "рахунок" | "account" | "iban"
        ) {
            continue;
        }
        let digits: String = m.as_str().chars().filter(char::is_ascii_digit).collect();
        let grouped = digits.len() != m.as_str().len();
        let common = digits.starts_with(['2', '3', '4', '5', '6']);
        let valid = luhn(&digits) && digits.bytes().any(|b| b != digits.as_bytes()[0]);
        let tier = if valid && (common || grouped || labelled) {
            "high"
        } else if labelled || grouped || (common && digits.len() == 16) {
            "medium"
        } else if digits.len() >= 16 {
            "low"
        } else {
            continue;
        };
        out.push(item(m.range(), "card", tier, &digits));
    }
    out
}

// A printed tax label is stronger evidence than a bare ten-digit number.
// Include common Latin/Cyrillic OCR substitutions in Ukrainian abbreviations.
pub(super) fn tax_label(text: &str) -> bool {
    let s = text
        .trim_matches(|c: char| !c.is_alphabetic())
        .to_lowercase();
    matches!(
        s.as_str(),
        "іпн"
            | "рнокпп"
            | "inh"
            | "іпh"
            | "iпн"
            | "інн"
            | "ipn"
            | "phoknn"
            | "phokпп"
            | "rnokpp"
            | "tin"
    )
}

pub(super) fn wrapped(
    lines: &[Vec<super::Word>],
    width: u32,
    height: u32,
) -> Vec<super::Detection> {
    use super::{Continuation, Detection, Word};
    let mut out = Vec::new();
    let compact = |word: &Word| {
        word.text
            .trim_matches(['(', ')', ',', ';', '.'])
            .replace([' ', '-'], "")
            .to_ascii_uppercase()
    };
    for row in lines {
        for (i, first) in row.iter().enumerate() {
            let mut code = compact(first);
            if code.len() < 2
                || !code.is_ascii()
                || !code.bytes().all(|c| c.is_ascii_alphanumeric())
            {
                continue;
            }
            let Some(expected) = length(&code[..2]) else {
                continue;
            };
            let mut last = first;
            for word in &row[i + 1..] {
                let part = compact(word);
                if part.is_empty()
                    || !part.bytes().all(|c| c.is_ascii_alphanumeric())
                    || code.len() + part.len() > expected
                {
                    break;
                }
                code.push_str(&part);
                last = word;
            }
            if code.len() < 8
                || code.len() >= expected
                || !code[2..4].bytes().all(|b| b.is_ascii_digit())
            {
                continue;
            }
            let h = (first.bottom - first.y).max(8);
            let mut best = None;
            for next in lines {
                let Some(start) = next.first() else { continue };
                if start.y <= first.y + h / 2
                    || start.y > first.bottom + h * 3 / 2
                    || (start.x.abs_diff(first.x) > h * 2 && start.x.abs_diff(row[0].x) > h)
                {
                    continue;
                }
                let mut full = code.clone();
                for end in next {
                    let part = compact(end);
                    if part.is_empty() || !part.bytes().all(|b| b.is_ascii_alphanumeric()) {
                        break;
                    }
                    full.push_str(&part);
                    if full.len() >= expected {
                        if full.len() == expected
                            && (mod97(&full)
                                || (&full[..2] == "UA"
                                    && full[2..].bytes().all(|c| c.is_ascii_digit())))
                        {
                            best = Some(Detection {
                                kind: "iban",
                                tier: "medium",
                                value: format!("•••• {}", &full[full.len() - 4..]),
                                x: first.x.saturating_sub(3),
                                y: first.y.min(last.y).saturating_sub(2),
                                right: (last.right + 3).min(width),
                                bottom: (first.bottom.max(last.bottom) + 3).min(height),
                                continuation: Some(Continuation {
                                    x: start.x.saturating_sub(3),
                                    y: start.y.min(end.y).saturating_sub(2),
                                    right: (end.right + 3).min(width),
                                    bottom: (start.bottom.max(end.bottom) + 3).min(height),
                                }),
                            });
                        }
                        break;
                    }
                }
                if best.is_some() {
                    break;
                }
            }
            if let Some(d) = best {
                out.push(d)
            }
        }
    }
    out
}
