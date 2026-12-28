//! Evidence specific to pasted text. Scores change selection priority,
//! never the span. Keep ambiguous numeric identifiers available for review.
use super::{contacts::Contact, text_roles, Field};
use regex::Regex;
use std::sync::LazyLock;

// Only score labels next to this number. A previous value, column or sentence
// cannot silently turn a contact later in the paragraph into a tracking code.
static REFERENCE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
    r"(?x)\b(?:
      (?:transaction|parcel|shipment|voyage|seal|build|acquisition|registration|asset|tracking|serial|student|inventory|support|client|service|escrow|device|visitor\s+badge)
         \s+(?:id|number|no|serial|reference|request|code|file|carries)
      | (?:transfer|payment|transaction)\s+ref
      | (?:серійний|трек)\s+номер(?:\s+(?:лічильника|пристрою))?
      | (?:номер|код)\s+(?:черги|візиту|запиту|талона|посилки|відправлення)
      | isbn(?:\s+1[03])?|barcode|штрихкод|відправлення|партія
    )$").unwrap()
});

static WEAK: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
    r"\b(?:ref|reference|case|appointment|trace|ticket|запит|справа|заявка|код|ідентифікатор|id)$"
).unwrap()
});

static CONTACT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
    r"\b(?:call|ring|sms|text|mobile|fax|phone|telephone|voicemail|телефон|телефонуйте|наберіть|подзвоніть)(?:\s+(?:me|at|is|on|за|на|номером)){0,3}$"
).unwrap()
});

pub(super) fn keep(line: &str, hit: &mut Contact, field: Field) -> bool {
    if !matches!(hit.kind, "phone" | "card") {
        return true;
    }
    let value = &line[hit.span.clone()];
    let before = &line[..hit.span.start];
    let start = before.char_indices().rev().nth(95).map_or(0, |(i, _)| i);
    let raw = &before[start..];
    let prefix = raw
        .trim_end_matches(|c: char| !c.is_alphanumeric())
        .to_lowercase()
        .replace(['_', '-', '‑'], " ");

    // Explicit personal labels take priority over weaker number patterns.
    if matches!(
        field,
        Field::Card | Field::Phone | Field::Identity | Field::Tax
    ) || value.starts_with('+')
    {
        return true;
    }
    let digits = value.bytes().filter(u8::is_ascii_digit).count();
    let suffix = &line[hit.span.end..];
    let end = suffix
        .char_indices()
        .nth(80)
        .map_or(suffix.len(), |(i, _)| i);
    let following = &suffix[..end];
    let trailing = text_roles::trailing(following);
    if hit.kind == "phone" {
        match (digits, trailing) {
            (9, Field::Identity) => {
                hit.kind = "identity";
                hit.tier = "high";
                return true;
            }
            (10, Field::Tax) => {
                hit.kind = "tax";
                hit.tier = "high";
                return true;
            }
            (_, Field::Phone) => return true,
            _ => {}
        }
        if digits == 9
            && following.starts_with(" under ")
            && text_roles::role(following.split(['”', '"']).next().unwrap_or("")) == Field::Identity
        {
            hit.kind = "identity";
            hit.tier = "high";
            return true;
        }
        let suffix = &line[hit.span.end..];
        let end = suffix
            .char_indices()
            .nth(40)
            .map_or(suffix.len(), |(i, _)| i);
        let after = suffix[..end]
            .trim_start_matches([' ', '(', ';', '"', '«'])
            .to_lowercase();
        if digits == 9
            && (after.starts_with("номер id-картки") || after.starts_with("national id)"))
        {
            hit.kind = "identity";
            hit.tier = "high";
            return true;
        }
        if digits == 10
            && (after.starts_with("рнокпп")
                || after.starts_with("іпн ")
                || after.starts_with("tax id)"))
        {
            hit.kind = "tax";
            hit.tier = "high";
            return true;
        }
        if CONTACT.is_match(&prefix) {
            if hit.tier == "low" {
                hit.tier = "medium";
            }
            return true;
        }
    }

    // A structured inventory cell is stronger evidence than a bare "ID".
    // Grouping, parentheses and a leading zero counter weak negative cues.
    let metadata = trailing == Field::Reference
        || matches!(field, Field::Reference | Field::BarcodeList)
        || REFERENCE.is_match(&prefix)
        || (raw.trim_start().starts_with("UID:") && !raw.contains(' '))
        || (prefix.ends_with("код дк 021") && value.contains('—'));
    let ambiguous = WEAK.is_match(&prefix)
        || prefix
            .split_whitespace()
            .rev()
            .take(4)
            .any(|w| w == "reference");
    if !metadata && (!ambiguous || (hit.kind == "card" && hit.tier == "high")) {
        return true;
    }
    let mut score = if metadata { -6 } else { -3 };
    if value.starts_with('0') && digits == 10 {
        score += 1;
    }
    if value.contains(['(', ')']) {
        score += 4;
    }
    if value.contains([' ', '.', '‑']) {
        score += 2;
    }
    if hit.kind == "card" && hit.tier == "high" {
        score += 2;
    }
    if score <= -4 {
        return false;
    }
    if score < 0 {
        hit.tier = "low";
    }
    true
}
