//! Contact rules take text and return half-open UTF-8 byte ranges in that
//! same string. Slice the original with &text[span]. These are not JavaScript
//! UTF-16 positions. Each occurrence keeps its own range, even for repeats.
use super::Field;
use regex::Regex;
use std::{ops::Range, sync::LazyLock};

pub(super) struct Contact {
    pub span: Range<usize>,
    pub kind: &'static str,
    pub tier: &'static str,
}

// Allow OCR spaces around @ and dots. Do not consume the preceding label.
pub(super) static EMAIL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)[\p{L}0-9_%+-]+(?:\s*\.\s*[\p{L}0-9_%+-]+)*\s*@\s*[\p{L}0-9-]+(?:\s*\.\s*[\p{L}0-9-]+)*\s*\.\s*[\p{L}]{2,24}(?:\b|_+\b)").unwrap()
});
static PHONE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?:\+\s*|\()?[0-9](?:[ ()./–—‑−-]{0,6}[0-9]){8,14}").unwrap());

pub(super) static DATE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^(?:\d{4}[-/]\d{2}[-/]\d{2}|\d{1,2}[./-]\d{1,2}[./-]\d{4}\b)").unwrap()
});

// Block IP addresses without changing the byte offsets of later phone numbers.
pub(super) fn exclude_ipv4(text: &mut String) {
    static IPV4: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"\b[0-9]{1,3}(?:\s*[.]\s*[0-9]{1,3}){3}\b").unwrap());
    let spans: Vec<_> = IPV4
        .find_iter(text)
        .filter(|m| {
            m.as_str()
                .split('.')
                .all(|s| s.trim().parse::<u8>().is_ok())
        })
        .map(|m| m.range())
        .collect();
    for span in spans {
        let barrier = "#".repeat(span.len());
        text.replace_range(span, &barrier);
    }
}

// Keep the original candidates for exclusion checks. P036 protects numeric
// substrings from phone and banking rules even when a mailbox gets trimmed.
pub(super) struct Emails<'a>(Vec<regex::Match<'a>>);

impl<'a> Emails<'a> {
    pub fn find(text: &'a str) -> Self {
        Self(EMAIL.find_iter(text).collect())
    }

    pub fn overlaps(&self, start: usize, end: usize) -> bool {
        self.0.iter().any(|m| m.start() < end && m.end() > start)
    }

    pub fn matches(&self) -> impl Iterator<Item = Contact> + '_ {
        self.0.iter().filter_map(|m| {
            let mut value = m.as_str().trim_end_matches('_');
            let (local, _) = value.split_once('@')?;
            if value.contains(" @")
                && matches!(
                    local.trim().to_lowercase().as_str(),
                    "або" | "or" | "and" | "та"
                )
            {
                return None;
            }
            // A sentence break followed by another word is not a domain suffix.
            if let Some((before, _)) = value.split_once(". ") {
                if EMAIL.is_match(before) {
                    value = before;
                }
            }
            Some(Contact {
                span: m.start()..m.start() + value.len(),
                kind: "email",
                tier: "high",
            })
        })
    }
}

/// Search may contain byte-preserving OCR corrections and barriers over
/// protected fields. Check adjacent characters in the untouched original.
pub(super) fn phones<'a>(
    original: &'a str,
    search: &'a str,
    emails: &'a Emails<'a>,
    field_at: impl Fn(usize) -> Field + 'a,
) -> impl Iterator<Item = Contact> + 'a {
    debug_assert_eq!(original.len(), search.len());
    PHONE.find_iter(search).filter_map(move |m| {
        let value = m.as_str();
        let digits: String = value.chars().filter(char::is_ascii_digit).collect();
        if emails.overlaps(m.start(), m.end())
            || original[..m.start()].ends_with(char::is_alphanumeric)
            || original[m.end()..].starts_with(char::is_alphanumeric)
            || digits.len() < 9
            || DATE.is_match(value)
            || original[..m.start()].ends_with("::")
        {
            return None;
        }
        let field = field_at(m.start());
        if !value.starts_with('+')
            && matches!(field, Field::Order | Field::Network)
            && !value.contains(['(', ')'])
        {
            return None;
        }
        let tax = field == Field::Tax && digits.len() == 10 && !value.starts_with('+');
        let tier = if tax
            || field == Field::Phone
            || value.starts_with('+')
            || (digits.starts_with('0') && digits.len() == 10)
        {
            "high"
        } else if digits.len() == 9 || (digits.len() > 12 && value == digits) {
            "low"
        } else {
            "medium"
        };
        Some(Contact {
            span: m.range(),
            kind: if tax { "tax" } else { "phone" },
            tier,
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rules::context::classify;

    #[test]
    fn email_ranges_preserve_unicode_and_surrounding_text() {
        let text = "📨 Пошта: (іра+tag@example.org),\r\n  or іра+tag@example.org. Next";
        let spans: Vec<_> = Emails::find(text).matches().map(|m| m.span).collect();
        assert_eq!(spans.len(), 2);
        assert_eq!(&text[..spans[0].start], "📨 Пошта: (");
        assert_eq!(&text[spans[0].end..spans[1].start], "),\r\n  or ");
        assert_eq!(&text[spans[1].end..], ". Next");
        // A future JS selection needs code units. Only redact the second occurrence.
        let second = spans[1].clone();
        let start = text[..second.start].encode_utf16().count();
        let end = text[..second.end].encode_utf16().count();
        assert_ne!(start, second.start);
        let mut units: Vec<_> = text.encode_utf16().collect();
        units.splice(start..end, "[email]".encode_utf16());
        assert_eq!(
            String::from_utf16(&units).unwrap(),
            "📨 Пошта: (іра+tag@example.org),\r\n  or [email]. Next"
        );
        for span in spans {
            assert_eq!(&text[span], "іра+tag@example.org");
        }
    }

    #[test]
    fn preserve_spacing_and_exclude_connectors() {
        let text = "або @example.org, and @example.org, test @ example . org__";
        let found: Vec<_> = Emails::find(text)
            .matches()
            .map(|m| &text[m.span])
            .collect();
        assert_eq!(found, ["test @ example . org"]);
    }

    #[test]
    fn numeric_candidates_are_reserved_before_email_cleanup() {
        let text = "or @1234567890.org";
        let emails = Emails::find(text);
        assert_eq!(emails.matches().count(), 0);
        assert_eq!(phones(text, text, &emails, |_| Field::Unknown).count(), 0);
    }

    #[test]
    fn number_ranges_use_local_labels_and_original_bytes() {
        let text = "📞 0675550111; Order ID 0675550111; ІПН 0675550111";
        let emails = Emails::find(text);
        let found: Vec<_> = phones(text, text, &emails, |start| classify(&text[..start]))
            .map(|m| (m.kind, m.tier, m.span))
            .collect();
        let first = "📞 ".len();
        assert_eq!(
            found,
            [
                ("phone", "high", first..first + 10),
                ("tax", "high", text.len() - 10..text.len())
            ]
        );
    }
}
